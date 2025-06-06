//! Instruction encoding for EVM bytecode generation

use evm_asm_ast::{Expression, Instruction};
use evm_asm_evm::get_opcode_info;

use crate::context::AssemblyContext;
use crate::error::{AssemblerError, AssemblerResult};

/// Encode an instruction to bytecode
pub fn encode_instruction(
    inst: &Instruction,
    ctx: &mut AssemblyContext,
) -> AssemblerResult<Vec<u8>> {
    // Handle generic PUSH instruction
    if inst.opcode.to_uppercase() == "PUSH" {
        if let Some(arg) = &inst.argument {
            let value = evaluate_argument(arg, ctx)?;
            let push_opcode = optimal_push_opcode(value);
            let opcode_info = get_opcode_info(&push_opcode)
                .ok_or_else(|| AssemblerError::InvalidOpcode(push_opcode.clone()))?;

            let mut bytecode = vec![opcode_info.opcode];
            bytecode.extend_from_slice(&encode_push_value(&push_opcode, value)?);
            return Ok(bytecode);
        } else {
            return Err(AssemblerError::ExpressionEvalError(
                "PUSH instruction requires an argument".to_string(),
            ));
        }
    }

    let opcode_info = get_opcode_info(&inst.opcode)
        .ok_or_else(|| AssemblerError::InvalidOpcode(inst.opcode.clone()))?;

    let mut bytecode = vec![opcode_info.opcode];

    // Handle specific PUSH instructions (PUSH1, PUSH2, etc.)
    if inst.opcode.starts_with("PUSH") && inst.opcode.len() > 4 {
        if let Some(arg) = &inst.argument {
            let value = evaluate_argument(arg, ctx)?;
            let push_bytes = encode_push_value(&inst.opcode, value)?;
            bytecode.extend_from_slice(&push_bytes);
        } else {
            return Err(AssemblerError::ExpressionEvalError(
                "PUSH instruction requires an argument".to_string(),
            ));
        }
    } else if inst.opcode == "JUMP" || inst.opcode == "JUMPI" {
        // JUMP/JUMPI might have optional arguments
        if let Some(arg) = &inst.argument {
            // If there's an argument, it should be pushed before the jump
            let value = evaluate_argument(arg, ctx)?;
            let push_opcode = optimal_push_opcode(value);
            let push_info = get_opcode_info(&push_opcode)
                .ok_or_else(|| AssemblerError::InvalidOpcode(push_opcode.clone()))?;

            // Emit PUSH instruction first
            let mut push_bytecode = vec![push_info.opcode];
            push_bytecode.extend_from_slice(&encode_push_value(&push_opcode, value)?);

            // Return both PUSH and JUMP/JUMPI
            push_bytecode.push(bytecode[0]);
            return Ok(push_bytecode);
        }
    }

    Ok(bytecode)
}

/// Evaluate an instruction argument (expression) to a concrete value
fn evaluate_argument(expr: &Expression, ctx: &AssemblyContext) -> AssemblerResult<u64> {
    match expr {
        Expression::Number(n) => parse_number(n),
        Expression::LabelRef(label) => {
            // Handle label references
            let address = if label.starts_with('.') {
                // Dotted labels can't be jumped to directly
                return Err(AssemblerError::DottedLabelJump(label.clone()));
            } else {
                ctx.get_label_address(label)
                    .ok_or_else(|| AssemblerError::LabelNotFound(label.clone()))?
            };
            Ok(address as u64)
        }
        Expression::Identifier(name) => {
            // Look up constant value from symbols
            if let Some(symbol) = ctx.symbols.lookup(name) {
                if let Some(value_str) = &symbol.value {
                    // Parse the value (might be in hex format like "0x64")
                    parse_number(value_str)
                } else {
                    Err(AssemblerError::ExpressionEvalError(format!(
                        "Symbol {} has no value",
                        name
                    )))
                }
            } else {
                Err(AssemblerError::ExpressionEvalError(format!(
                    "Unknown identifier: {}",
                    name
                )))
            }
        }
        Expression::BinaryOp { left, op, right } => {
            let left_val = evaluate_argument(left, ctx)?;
            let right_val = evaluate_argument(right, ctx)?;

            use evm_asm_ast::BinaryOperator;
            let result = match op {
                BinaryOperator::Add => left_val.wrapping_add(right_val),
                BinaryOperator::Sub => left_val.wrapping_sub(right_val),
                BinaryOperator::Mul => left_val.wrapping_mul(right_val),
                BinaryOperator::Div => {
                    if right_val == 0 {
                        return Err(AssemblerError::ExpressionEvalError(
                            "Division by zero".to_string(),
                        ));
                    }
                    left_val / right_val
                }
                BinaryOperator::Mod => {
                    if right_val == 0 {
                        return Err(AssemblerError::ExpressionEvalError(
                            "Modulo by zero".to_string(),
                        ));
                    }
                    left_val % right_val
                }
                BinaryOperator::Shl => left_val << (right_val & 0x3f),
                BinaryOperator::Shr => left_val >> (right_val & 0x3f),
                BinaryOperator::BitAnd => left_val & right_val,
                BinaryOperator::BitOr => left_val | right_val,
                BinaryOperator::BitXor => left_val ^ right_val,
            };
            Ok(result)
        }
        _ => Err(AssemblerError::ExpressionEvalError(format!(
            "Cannot evaluate expression: {:?}",
            expr
        ))),
    }
}

/// Parse a number string (decimal or hex)
fn parse_number(s: &str) -> AssemblerResult<u64> {
    if s.starts_with("0x") || s.starts_with("0X") {
        u64::from_str_radix(&s[2..], 16)
    } else {
        s.parse::<u64>()
    }
    .map_err(|_| AssemblerError::ExpressionEvalError(format!("Invalid number: {}", s)))
}

/// Encode a value for a PUSH instruction
fn encode_push_value(opcode: &str, value: u64) -> AssemblerResult<Vec<u8>> {
    // Extract the number of bytes from the opcode (e.g., "PUSH1" -> 1)
    let push_size = opcode[4..]
        .parse::<usize>()
        .map_err(|_| AssemblerError::InvalidOpcode(opcode.to_string()))?;

    if push_size > 32 {
        return Err(AssemblerError::PushValueTooLarge(push_size));
    }

    // Convert to big-endian bytes
    let value_bytes = value.to_be_bytes();

    // Find the minimal representation
    let mut start_idx = 0;
    for (i, &byte) in value_bytes.iter().enumerate() {
        if byte != 0 {
            start_idx = i;
            break;
        }
    }

    // If value is 0, we need at least 1 byte
    if value == 0 {
        start_idx = 7;
    }

    let needed_bytes = 8 - start_idx;
    if needed_bytes > push_size {
        return Err(AssemblerError::ExpressionEvalError(format!(
            "Value {} requires {} bytes but {} only supports {} bytes",
            value, needed_bytes, opcode, push_size
        )));
    }

    // Pad with zeros if needed
    let mut result = vec![0u8; push_size];
    let copy_start = push_size.saturating_sub(needed_bytes);
    result[copy_start..].copy_from_slice(&value_bytes[start_idx..]);

    Ok(result)
}

/// Determine the optimal PUSH opcode for a value
fn optimal_push_opcode(value: u64) -> String {
    if value == 0 {
        return "PUSH1".to_string();
    }

    let bytes_needed = (64 - value.leading_zeros()).div_ceil(8) as usize;
    format!("PUSH{}", bytes_needed.max(1))
}
