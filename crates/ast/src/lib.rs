//! Abstract Syntax Tree definitions for EVM Assembly
//!
//! This module defines the AST nodes that represent the structure of a geas program.

use serde::{Deserialize, Serialize};

/// Represents a complete EVM assembly program
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Program {
    /// List of statements in the program
    pub statements: Vec<Statement>,
    /// Source file path
    pub source_file: Option<String>,
}

/// A single statement in the program
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Statement {
    /// An EVM instruction (e.g., PUSH1, ADD, etc.)
    Instruction(Instruction),
    /// A label definition (e.g., "label:")
    Label(Label),
    /// A macro definition
    MacroDefinition(MacroDefinition),
    /// A macro invocation
    MacroInvocation(MacroInvocation),
    /// A pragma directive
    Pragma(Pragma),
    /// An include directive
    Include(Include),
    /// An assemble directive
    Assemble(Assemble),
    /// A comment
    Comment(String),
    /// Raw data bytes (used internally for #assemble)
    Data(Vec<u8>),
}

/// Represents an EVM instruction
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Instruction {
    /// The opcode name (e.g., "PUSH1", "ADD")
    pub opcode: String,
    /// Optional argument (for PUSH instructions)
    pub argument: Option<Expression>,
    /// Source location
    pub span: Span,
}

/// Represents a label in the code
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Label {
    /// Label name
    pub name: String,
    /// Whether this is a dotted label (doesn't emit JUMPDEST)
    pub is_dotted: bool,
    /// Source location
    pub span: Span,
}

/// Represents an expression (used in PUSH arguments and macro definitions)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expression {
    /// A numeric literal
    Number(String),
    /// A label reference (e.g., @label)
    LabelRef(String),
    /// A macro parameter reference (e.g., $param)
    ParamRef(String),
    /// An identifier (macro name or constant)
    Identifier(String),
    /// A binary operation
    BinaryOp {
        left: Box<Expression>,
        op: BinaryOperator,
        right: Box<Expression>,
    },
    /// A function call (builtin or macro)
    FunctionCall { name: String, args: Vec<Expression> },
    /// A string literal
    String(String),
}

/// Binary operators supported in expressions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinaryOperator {
    Add,    // +
    Sub,    // -
    Mul,    // *
    Div,    // /
    Mod,    // %
    Shl,    // <<
    Shr,    // >>
    BitAnd, // &
    BitOr,  // |
    BitXor, // ^
}

/// Macro definition types
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MacroDefinition {
    /// Expression macro: #define name = expr
    Expression {
        name: String,
        params: Vec<String>,
        body: Expression,
        span: Span,
    },
    /// Instruction macro: #define %name { ... }
    Instruction {
        name: String,
        params: Vec<String>,
        body: Vec<Statement>,
        span: Span,
    },
}

/// Macro invocation
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MacroInvocation {
    /// Macro name (with or without %)
    pub name: String,
    /// Arguments passed to the macro
    pub args: Vec<Expression>,
    /// Source location
    pub span: Span,
}

/// Pragma directive
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pragma {
    /// Pragma type (e.g., "target")
    pub pragma_type: String,
    /// Pragma value
    pub value: String,
    /// Source location
    pub span: Span,
}

/// Include directive
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Include {
    /// File path to include
    pub path: String,
    /// Source location
    pub span: Span,
}

/// Assemble directive
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Assemble {
    /// File path to assemble
    pub path: String,
    /// Source location
    pub span: Span,
}

/// Source location information
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct Span {
    /// Starting byte offset
    pub start: usize,
    /// Ending byte offset
    pub end: usize,
    /// Line number (1-indexed)
    pub line: usize,
    /// Column number (1-indexed)
    pub column: usize,
}

impl Span {
    /// Create a new span
    pub fn new(start: usize, end: usize, line: usize, column: usize) -> Self {
        Self {
            start,
            end,
            line,
            column,
        }
    }

    /// Create an empty span
    pub fn empty() -> Self {
        Self::default()
    }
}

/// Helper trait for AST nodes that have a span
pub trait HasSpan {
    fn span(&self) -> Span;
}

impl HasSpan for Statement {
    fn span(&self) -> Span {
        match self {
            Statement::Instruction(i) => i.span,
            Statement::Label(l) => l.span,
            Statement::MacroDefinition(m) => match m {
                MacroDefinition::Expression { span, .. } => *span,
                MacroDefinition::Instruction { span, .. } => *span,
            },
            Statement::MacroInvocation(m) => m.span,
            Statement::Pragma(p) => p.span,
            Statement::Include(i) => i.span,
            Statement::Assemble(a) => a.span,
            Statement::Comment(_) => Span::empty(), // Comments don't have spans in our model
            Statement::Data(_) => Span::empty(), // Data doesn't have a span (generated internally)
        }
    }
}
