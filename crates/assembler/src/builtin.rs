//! Builtin function evaluation

use alloy_primitives::keccak256;

use crate::error::{AssemblerError, AssemblerResult};

/// Evaluate a builtin function call
pub fn evaluate_builtin(name: &str, args: &[ast::Expression]) -> AssemblerResult<Vec<u8>> {
    match name {
        ".selector" => {
            if args.len() != 1 {
                return Err(AssemblerError::ExpressionEvalError(format!(
                    "{} requires exactly 1 argument",
                    name
                )));
            }

            // Extract the function signature string
            let sig = match &args[0] {
                ast::Expression::String(s) => s,
                _ => {
                    return Err(AssemblerError::ExpressionEvalError(format!(
                        "{} requires a string argument",
                        name
                    )))
                }
            };

            // Compute keccak256 and take first 4 bytes
            let hash = keccak256(sig.as_bytes());
            Ok(hash[..4].to_vec())
        }

        ".keccak256" => {
            if args.len() != 1 {
                return Err(AssemblerError::ExpressionEvalError(format!(
                    "{} requires exactly 1 argument",
                    name
                )));
            }

            // Extract the string to hash
            let data = match &args[0] {
                ast::Expression::String(s) => s.as_bytes(),
                _ => {
                    return Err(AssemblerError::ExpressionEvalError(format!(
                        "{} requires a string argument",
                        name
                    )))
                }
            };

            // Compute keccak256
            let hash = keccak256(data);
            Ok(hash.to_vec())
        }

        ".topic" => {
            if args.len() != 1 {
                return Err(AssemblerError::ExpressionEvalError(format!(
                    "{} requires exactly 1 argument",
                    name
                )));
            }

            // Extract the event signature string
            let sig = match &args[0] {
                ast::Expression::String(s) => s,
                _ => {
                    return Err(AssemblerError::ExpressionEvalError(format!(
                        "{} requires a string argument",
                        name
                    )))
                }
            };

            // Compute keccak256 for event topic
            let hash = keccak256(sig.as_bytes());
            Ok(hash.to_vec())
        }

        _ => Err(AssemblerError::ExpressionEvalError(format!(
            "Unknown builtin function: {}",
            name
        ))),
    }
}
