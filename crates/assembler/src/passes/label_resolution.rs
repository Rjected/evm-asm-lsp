//! Label resolution pass - calculate addresses for all labels

use ast::{Expression, Program, Statement};
use evm::get_opcode_info;

use crate::codegen::push_value::PushValue;
use crate::context::AssemblyContext;
use crate::error::{AssemblerError, AssemblerResult};

/// Resolve all label addresses in the program
pub fn resolve_labels(program: &Program, ctx: &mut AssemblyContext) -> AssemblerResult<()> {
    let mut current_offset = ctx.bytecode.len();

    for statement in &program.statements {
        match statement {
            Statement::Label(label) => {
                // Set the label's address
                if label.name.starts_with('.') {
                    // Dotted labels don't generate JUMPDEST
                    ctx.set_label_address(label.name.clone(), current_offset);
                } else {
                    // Regular labels generate JUMPDEST
                    ctx.set_label_address(label.name.clone(), current_offset);
                    current_offset += 1; // JUMPDEST opcode
                }
            }
            Statement::Instruction(inst) => {
                // Calculate instruction size
                let size = estimate_instruction_size(inst, ctx)?;
                current_offset += size;
            }
            Statement::Data(data) => {
                current_offset += data.len();
            }
            _ => {} // Other statements don't affect addresses
        }
    }

    Ok(())
}

/// Estimate the size of an instruction (including immediate data)
fn estimate_instruction_size(
    inst: &ast::Instruction,
    ctx: &AssemblyContext,
) -> AssemblerResult<usize> {
    // Handle generic PUSH instruction
    if inst.opcode.to_uppercase() == "PUSH" {
        if let Some(arg) = &inst.argument {
            let value = estimate_push_value(arg, ctx)?;
            let push_size = value.byte_size();
            return Ok(1 + push_size); // opcode + data
        } else {
            return Err(AssemblerError::ExpressionEvalError(
                "PUSH instruction requires an argument".to_string(),
            ));
        }
    }

    let _opcode_info = get_opcode_info(&inst.opcode)
        .ok_or_else(|| AssemblerError::InvalidOpcode(inst.opcode.clone()))?;

    let mut size = 1; // Opcode itself

    if inst.opcode.starts_with("PUSH") && inst.opcode.len() > 4 {
        // PUSH instructions include immediate data
        let push_size = inst.opcode[4..]
            .parse::<usize>()
            .map_err(|_| AssemblerError::InvalidOpcode(inst.opcode.clone()))?;
        size += push_size;
    } else if (inst.opcode == "JUMP" || inst.opcode == "JUMPI") && inst.argument.is_some() {
        // If JUMP/JUMPI has an argument, we need to add a PUSH instruction
        if let Some(arg) = &inst.argument {
            let value = estimate_expression_value(arg, ctx)?;
            let push_size = calculate_push_size(value);
            size += 1 + push_size; // PUSH opcode + data
        }
    }

    Ok(size)
}

/// Estimate the value of a PUSH expression (can handle large values)
fn estimate_push_value(expr: &Expression, ctx: &AssemblyContext) -> AssemblerResult<PushValue> {
    match expr {
        Expression::Number(n) => {
            // Try to parse as PushValue which handles large numbers
            PushValue::from_str(n)
        }
        Expression::LabelRef(_) => {
            // Labels can be at most the size of the bytecode
            // Use a conservative estimate (3 bytes for addresses up to 16MB)
            Ok(PushValue::from_u64(0xFFFFFF))
        }
        Expression::Identifier(name) => {
            // Try to look up the value
            if let Some(symbol) = ctx.symbols.lookup(name) {
                if let Some(value_str) = &symbol.value {
                    // Try to parse the value
                    if let Ok(push_val) = PushValue::from_str(value_str) {
                        return Ok(push_val);
                    }
                }
            }
            // Conservative estimate
            Ok(PushValue::from_u64(0xFFFFFFFF))
        }
        Expression::BinaryOp { .. } => {
            // Conservative estimate for complex expressions
            Ok(PushValue::from_u64(0xFFFFFFFF))
        }
        _ => Ok(PushValue::from_u64(0xFFFFFFFF)),
    }
}

/// Estimate the value of an expression (for determining PUSH sizes)
/// This is a conservative estimate - we use maximum possible values
fn estimate_expression_value(expr: &Expression, ctx: &AssemblyContext) -> AssemblerResult<u64> {
    match expr {
        Expression::Number(n) => if n.starts_with("0x") || n.starts_with("0X") {
            u64::from_str_radix(&n[2..], 16)
        } else {
            n.parse::<u64>()
        }
        .map_err(|_| AssemblerError::ExpressionEvalError(format!("Invalid number: {}", n))),
        Expression::LabelRef(_) => {
            // Labels can be at most the size of the bytecode
            // Use a conservative estimate (3 bytes for addresses up to 16MB)
            Ok(0xFFFFFF)
        }
        Expression::Identifier(name) => {
            // Try to look up the value
            if let Some(symbol) = ctx.symbols.lookup(name) {
                if let Some(value_str) = &symbol.value {
                    // Try to parse the value
                    if let Some(stripped) = value_str.strip_prefix("0x") {
                        if let Ok(val) = u64::from_str_radix(stripped, 16) {
                            return Ok(val);
                        }
                    }
                }
            }
            // Conservative estimate
            Ok(0xFFFFFFFF)
        }
        Expression::BinaryOp { .. } => {
            // Conservative estimate for complex expressions
            Ok(0xFFFFFFFF)
        }
        _ => Ok(0xFFFFFFFF),
    }
}

/// Calculate the number of bytes needed for a PUSH instruction
fn calculate_push_size(value: u64) -> usize {
    if value == 0 {
        1
    } else {
        (64 - value.leading_zeros()).div_ceil(8) as usize
    }
}
