//! Error types for the assembler

use thiserror::Error;

/// Assembler error type
#[derive(Error, Debug)]
pub enum AssemblerError {
    /// Parser error
    #[error("Parse error: {0}")]
    ParseError(#[from] anyhow::Error),

    /// Label not found
    #[error("Label not found: {0}")]
    LabelNotFound(String),

    /// Macro not found
    #[error("Macro not found: {0}")]
    MacroNotFound(String),

    /// Circular macro expansion
    #[error("Circular macro expansion detected: {0}")]
    CircularMacroExpansion(String),

    /// Invalid parameter reference
    #[error("Invalid parameter reference: ${0}")]
    InvalidParameterRef(String),

    /// Parameter count mismatch
    #[error("Macro {0} expects {1} parameters, got {2}")]
    ParameterCountMismatch(String, usize, usize),

    /// Expression evaluation error
    #[error("Failed to evaluate expression: {0}")]
    ExpressionEvalError(String),

    /// Invalid opcode
    #[error("Invalid opcode: {0}")]
    InvalidOpcode(String),

    /// Invalid push size
    #[error("PUSH value too large: {0} bytes (max 32)")]
    PushValueTooLarge(usize),

    /// Include file not found
    #[error("Include file not found: {0}")]
    IncludeNotFound(String),

    /// Dotted label jump
    #[error("Cannot jump to dotted label: {0}")]
    DottedLabelJump(String),

    /// Invalid builtin function
    #[error("Invalid builtin function: {0}")]
    InvalidBuiltin(String),
}

/// Result type for assembler operations
pub type AssemblerResult<T> = Result<T, AssemblerError>;
