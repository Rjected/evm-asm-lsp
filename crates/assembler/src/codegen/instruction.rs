//! Instruction encoding for EVM bytecode generation

use ast::{Expression, Instruction};
use evm::get_opcode_info;

use super::push_value::PushValue;
use crate::builtin::evaluate_builtin;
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
            let value = evaluate_push_argument(arg, ctx)?;
            let push_opcode = value.optimal_push_opcode();
            let opcode_info = get_opcode_info(&push_opcode)
                .ok_or_else(|| AssemblerError::InvalidOpcode(push_opcode.clone()))?;

            let mut bytecode = vec![opcode_info.opcode];
            let push_size = push_opcode[4..]
                .parse::<usize>()
                .map_err(|_| AssemblerError::InvalidOpcode(push_opcode.clone()))?;
            bytecode.extend_from_slice(&value.encode_for_push(push_size)?);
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
            let value = evaluate_push_argument(arg, ctx)?;
            let push_size = inst.opcode[4..]
                .parse::<usize>()
                .map_err(|_| AssemblerError::InvalidOpcode(inst.opcode.clone()))?;

            if push_size > 32 {
                return Err(AssemblerError::PushValueTooLarge(push_size));
            }

            bytecode.extend_from_slice(&value.encode_for_push(push_size)?);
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
            let push_value = PushValue::from_u64(value);
            let push_opcode = push_value.optimal_push_opcode();
            let push_info = get_opcode_info(&push_opcode)
                .ok_or_else(|| AssemblerError::InvalidOpcode(push_opcode.clone()))?;

            // Emit PUSH instruction first
            let mut push_bytecode = vec![push_info.opcode];
            let push_size = push_opcode[4..]
                .parse::<usize>()
                .map_err(|_| AssemblerError::InvalidOpcode(push_opcode.clone()))?;
            push_bytecode.extend_from_slice(&push_value.encode_for_push(push_size)?);

            // Return both PUSH and JUMP/JUMPI
            push_bytecode.push(bytecode[0]);
            return Ok(push_bytecode);
        }
    }

    Ok(bytecode)
}

/// Evaluate an instruction argument that can be a large value (for PUSH)
fn evaluate_push_argument(expr: &Expression, ctx: &AssemblyContext) -> AssemblerResult<PushValue> {
    match expr {
        Expression::Number(n) => PushValue::from_str(n),
        Expression::LabelRef(label) => {
            // Label references are addresses, so they fit in u64
            let address = if label.starts_with('.') {
                // Dotted labels can't be jumped to directly
                return Err(AssemblerError::DottedLabelJump(label.clone()));
            } else {
                ctx.get_label_address(label)
                    .ok_or_else(|| AssemblerError::LabelNotFound(label.clone()))?
            };
            Ok(PushValue::from_u64(address as u64))
        }
        Expression::Identifier(name) => {
            // Look up constant value from symbols
            if let Some(symbol) = ctx.symbols.lookup(name) {
                if let Some(value_str) = &symbol.value {
                    // Parse the value (might be in hex format like "0x64")
                    PushValue::from_str(value_str)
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
            // For binary operations, we evaluate to u64 for now
            // This is a limitation but reasonable for most arithmetic
            let left_val = evaluate_argument(left, ctx)?;
            let right_val = evaluate_argument(right, ctx)?;

            use ast::BinaryOperator;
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
            Ok(PushValue::from_u64(result))
        }
        Expression::FunctionCall { name, args } => {
            // Evaluate builtin function
            let result = evaluate_builtin(name, args)?;
            Ok(PushValue::from(result))
        }
        _ => Err(AssemblerError::ExpressionEvalError(format!(
            "Cannot evaluate expression: {:?}",
            expr
        ))),
    }
}

/// Evaluate an instruction argument (expression) to a concrete u64 value
/// This is used for addresses and other values that must fit in 64 bits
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

            use ast::BinaryOperator;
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

/// Parse a number string (decimal or hex) that must fit in u64
fn parse_number(s: &str) -> AssemblerResult<u64> {
    if s.starts_with("0x") || s.starts_with("0X") {
        u64::from_str_radix(&s[2..], 16)
    } else {
        s.parse::<u64>()
    }
    .map_err(|_| AssemblerError::ExpressionEvalError(format!("Invalid number: {}", s)))
}
