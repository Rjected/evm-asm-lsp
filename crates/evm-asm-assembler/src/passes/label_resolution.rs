//! Label resolution pass - calculate addresses for all labels

use evm_asm_ast::{Expression, Program, Statement};
use evm_asm_evm::get_opcode_info;

use crate::context::AssemblyContext;
use crate::error::{AssemblerError, AssemblerResult};

/// Resolve all label addresses in the program
pub fn resolve_labels(program: &Program, ctx: &mut AssemblyContext) -> AssemblerResult<()> {
    // First pass: calculate label addresses
    let mut current_address = 0usize;

    for stmt in &program.statements {
        match stmt {
            Statement::Label(label) => {
                ctx.set_label_address(label.name.clone(), current_address);
            }
            Statement::Instruction(inst) => {
                // Calculate instruction size
                let size = calculate_instruction_size(inst, ctx)?;
                current_address += size;
            }
            Statement::Data(data) => {
                // Data affects the address by its length
                current_address += data.len();
            }
            _ => {
                // Other statements don't affect addresses
            }
        }
    }

    Ok(())
}

/// Calculate the size of an instruction in bytes
fn calculate_instruction_size(
    inst: &evm_asm_ast::Instruction,
    ctx: &AssemblyContext,
) -> AssemblerResult<usize> {
    // Handle generic PUSH instruction
    if inst.opcode.to_uppercase() == "PUSH" {
        if let Some(arg) = &inst.argument {
            let value = estimate_expression_value(arg, ctx)?;
            let push_size = calculate_push_size(value);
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
