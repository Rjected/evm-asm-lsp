//! Builtin function evaluation

use sha3::{Digest, Keccak256};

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
            let mut hasher = Keccak256::new();
            hasher.update(sig.as_bytes());
            let hash = hasher.finalize();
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
            let mut hasher = Keccak256::new();
            hasher.update(data);
            let hash = hasher.finalize();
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
            let mut hasher = Keccak256::new();
            hasher.update(sig.as_bytes());
            let hash = hasher.finalize();
            Ok(hash.to_vec())
        }

        _ => Err(AssemblerError::ExpressionEvalError(format!(
            "Unknown builtin function: {}",
            name
        ))),
    }
}
