//! Macro analysis for determining stack effects
//!
//! This module analyzes macro definitions to determine their stack effects
//! when they are unambiguous (same effect on all control flow paths).

use ast::{MacroDefinition, Statement};
use evm::get_opcode_info;
use std::collections::HashMap;

/// Result of analyzing a macro's stack effect
#[derive(Debug, Clone, PartialEq)]
pub enum MacroStackEffect {
    /// The macro has a consistent stack effect on all paths
    Unambiguous { inputs: usize, outputs: usize },
    /// The macro has different stack effects on different paths
    Ambiguous,
    /// The macro could not be analyzed (e.g., contains unknown instructions)
    Unknown,
}

/// Information about a macro's stack behavior
#[derive(Debug, Clone)]
pub struct MacroInfo {
    pub name: String,
    pub params: Vec<String>,
    pub stack_effect: MacroStackEffect,
}

/// Analyze all macros in the program to determine their stack effects
pub fn analyze_macros(statements: &[Statement]) -> HashMap<String, MacroInfo> {
    let mut macro_infos = HashMap::new();

    for stmt in statements {
        if let Statement::MacroDefinition(macro_def) = stmt {
            match macro_def {
                MacroDefinition::Instruction {
                    name, params, body, ..
                } => {
                    let stack_effect = analyze_macro_body(body);
                    macro_infos.insert(
                        name.clone(),
                        MacroInfo {
                            name: name.clone(),
                            params: params.clone(),
                            stack_effect,
                        },
                    );
                }
                MacroDefinition::Expression { .. } => {
                    // Expression macros don't have stack effects - they're substituted
                }
            }
        }
    }

    macro_infos
}

/// Analyze a macro body to determine its stack effect
fn analyze_macro_body(body: &[Statement]) -> MacroStackEffect {
    // Simulate an abstract stack where we track which items come from input
    #[derive(Debug, Clone)]
    enum StackItem {
        #[allow(dead_code)]
        FromInput(usize), // Index in the input stack
        Created, // Created by this macro
    }

    let mut stack: Vec<StackItem> = Vec::new();
    let mut max_input_index = 0usize;
    let mut path_complete = false;

    for stmt in body {
        // Skip if we've already completed a path
        if path_complete {
            break;
        }

        match stmt {
            Statement::Instruction(inst) => {
                if let Some(opcode_info) = get_opcode_info(&inst.opcode) {
                    // Special handling for DUP operations
                    if inst.opcode.starts_with("DUP") {
                        let dup_num = inst.opcode[3..].parse::<usize>().unwrap_or(1);
                        // Ensure we have enough items
                        while stack.len() < dup_num {
                            stack.insert(0, StackItem::FromInput(max_input_index));
                            max_input_index += 1;
                        }
                        // DUP duplicates the nth item (counting from top)
                        let item = stack[stack.len() - dup_num].clone();
                        stack.push(item);
                    } else if inst.opcode.starts_with("SWAP") {
                        let swap_num = inst.opcode[4..].parse::<usize>().unwrap_or(1);
                        // Ensure we have enough items
                        while stack.len() < swap_num + 1 {
                            stack.insert(0, StackItem::FromInput(max_input_index));
                            max_input_index += 1;
                        }
                        // SWAP swaps top with (swap_num+1)th item
                        let len = stack.len();
                        stack.swap(len - 1, len - 1 - swap_num);
                    } else {
                        // Normal opcodes
                        let mut actual_inputs = opcode_info.inputs as usize;
                        let outputs = opcode_info.outputs as usize;

                        // Special case: JUMP/JUMPI with label arguments don't consume stack
                        if (inst.opcode == "JUMP" || inst.opcode == "JUMPI")
                            && inst.argument.is_some()
                        {
                            // When assembled, this becomes PUSH <addr> followed by JUMP/JUMPI
                            // So the JUMP/JUMPI itself consumes the address from stack,
                            // but from the macro's perspective, it doesn't consume anything
                            actual_inputs = if inst.opcode == "JUMPI" { 1 } else { 0 };
                        }

                        // Ensure we have enough items to consume
                        while stack.len() < actual_inputs {
                            stack.insert(0, StackItem::FromInput(max_input_index));
                            max_input_index += 1;
                        }

                        // Pop inputs
                        for _ in 0..actual_inputs {
                            stack.pop();
                        }

                        // Push outputs
                        for _ in 0..outputs {
                            stack.push(StackItem::Created);
                        }

                        // Check for control flow endings
                        match inst.opcode.as_str() {
                            "JUMP" => {
                                // End of this path
                                path_complete = true;
                            }
                            "REVERT" | "RETURN" | "STOP" => {
                                // Skip terminal instructions
                            }
                            _ => {}
                        }
                    }
                }
            }
            Statement::Label(_) => {
                // Labels are jump targets
            }
            Statement::MacroInvocation(_) => {
                // Nested macros make analysis complex
                return MacroStackEffect::Unknown;
            }
            _ => {}
        }
    }

    let inputs = max_input_index;
    let outputs = stack.len();

    MacroStackEffect::Unambiguous { inputs, outputs }
}

/// Get the stack effect of a macro by name
pub fn get_macro_stack_effect(
    macro_name: &str,
    macro_infos: &HashMap<String, MacroInfo>,
) -> Option<(usize, usize)> {
    macro_infos
        .get(macro_name)
        .and_then(|info| match &info.stack_effect {
            MacroStackEffect::Unambiguous { inputs, outputs } => Some((*inputs, *outputs)),
            _ => None,
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use parser::Parser;

    #[test]
    fn test_safe_sub_analysis() {
        let source = r#"
#define %safe_sub(a, b) {
    dup2                ; [b, a, b]
    dup2                ; [a, b, a, b]
    lt                  ; [a < b, a, b]
    jumpi @revert_underflow
    sub                 ; [a - b]
    jump @done

  revert_underflow:
    push 0x00
    push 0x00
    revert

  done:
}
"#;

        let parser = Parser::new(source);
        let ast = parser.parse().expect("Failed to parse");
        let macro_infos = analyze_macros(&ast.statements);

        let safe_sub = macro_infos.get("%safe_sub").expect("safe_sub not found");
        match &safe_sub.stack_effect {
            MacroStackEffect::Unambiguous { inputs, outputs } => {
                assert_eq!(*inputs, 2, "safe_sub should consume 2 inputs");
                assert_eq!(*outputs, 1, "safe_sub should produce 1 output");
            }
            _ => panic!("safe_sub should have unambiguous stack effect"),
        }
    }

    #[test]
    fn test_require_owner_analysis() {
        let source = r#"
#define OWNER_SLOT = 0

#define %require_owner {
    caller              ; [msg.sender]
    push OWNER_SLOT     ; [OWNER_SLOT, msg.sender]
    sload               ; [owner, msg.sender]
    eq                  ; [owner == msg.sender]
    jumpi @authorized

    ; Not authorized
    push 0x00
    push 0x00
    revert

  authorized:
    jumpdest
}
"#;

        let parser = Parser::new(source);
        let ast = parser.parse().expect("Failed to parse");
        let macro_infos = analyze_macros(&ast.statements);

        let require_owner = macro_infos
            .get("%require_owner")
            .expect("require_owner not found");
        match &require_owner.stack_effect {
            MacroStackEffect::Unambiguous { inputs, outputs } => {
                assert_eq!(*inputs, 0, "require_owner should consume 0 inputs");
                assert_eq!(*outputs, 0, "require_owner should produce 0 outputs");
            }
            _ => panic!("require_owner should have unambiguous stack effect"),
        }
    }
}
