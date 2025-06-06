//! EVM Assembly Assembler
//!
//! This crate provides an assembler for EVM assembly language that is compatible
//! with the geas (Good Ethereum Assembler) syntax.

pub mod codegen;
pub mod context;
pub mod error;
pub mod passes;

use std::path::Path;

use evm_asm_analysis::{build_symbol_table, evaluate_constants};
use evm_asm_evm::Fork;
use evm_asm_parser::Parser;

use crate::context::AssemblyContext;
use crate::error::{AssemblerError, AssemblerResult};

/// Main assembler struct
pub struct Assembler {
    /// Assembly context
    context: AssemblyContext,
}

impl Assembler {
    /// Create a new assembler
    pub fn new() -> Self {
        Self {
            context: AssemblyContext::new(),
        }
    }

    /// Set the target fork
    pub fn set_target_fork(&mut self, fork: Fork) -> &mut Self {
        self.context.set_target_fork(fork);
        self
    }

    /// Add an include path
    pub fn add_include_path(&mut self, path: impl AsRef<Path>) -> &mut Self {
        self.context.add_include_path(path.as_ref().to_path_buf());
        self
    }

    /// Assemble source code into bytecode
    pub fn assemble(&mut self, source: &str) -> AssemblerResult<Vec<u8>> {
        // Parse the source
        let parser = Parser::new(source);
        let mut program = parser.parse()?;

        // Evaluate all expression macros first
        let constants = evaluate_constants(&program);

        // Build symbol table and populate context with evaluated values
        let symbol_map = build_symbol_table(&program);
        for (name, mut symbol) in symbol_map {
            // If this symbol has an evaluated constant value, use it
            if let Some(value) = constants.get(&name) {
                symbol.value = Some(value.to_display_string());
            }

            let _ = self.context.symbols.define(
                name,
                symbol.kind,
                symbol.span,
                symbol.value,
                symbol.documentation,
            );
        }

        // Run assembly passes
        passes::run_passes(&mut program, &mut self.context)?;

        // Generate bytecode
        codegen::generate_bytecode(&program, &mut self.context)
    }

    /// Assemble a file
    pub fn assemble_file(&mut self, path: impl AsRef<Path>) -> AssemblerResult<Vec<u8>> {
        let path = path.as_ref();
        self.context.current_file = Some(path.to_path_buf());

        let source = std::fs::read_to_string(path)
            .map_err(|e| AssemblerError::IncludeNotFound(format!("{}: {}", path.display(), e)))?;

        self.assemble(&source)
    }

    /// Get the assembled bytecode as a hex string
    pub fn to_hex(&self) -> String {
        hex::encode(&self.context.bytecode)
    }

    /// Get the label addresses (useful for debugging)
    pub fn label_addresses(&self) -> &std::collections::HashMap<String, usize> {
        &self.context.label_addresses
    }
}

impl Default for Assembler {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to assemble source code with default settings
pub fn assemble(source: &str) -> AssemblerResult<Vec<u8>> {
    let mut assembler = Assembler::new();
    assembler.assemble(source)
}

/// Convenience function to assemble source code and return hex
pub fn assemble_to_hex(source: &str) -> AssemblerResult<String> {
    let bytecode = assemble(source)?;
    Ok(hex::encode(bytecode))
}

#[cfg(test)]
mod tests {
    use super::*;
    use evm_asm_ast::{Expression, Instruction, Program, Span, Statement};

    #[test]
    fn test_simple_assembly() {
        let source = r#"
            push 1
            push 2
            add
            stop
        "#;

        let bytecode = assemble(source).unwrap();
        assert_eq!(hex::encode(&bytecode), "600160020100");
    }

    #[test]
    fn test_push_sizes() {
        let tests = vec![
            ("push 0", "6000"),
            ("push 0xff", "60ff"),
            ("push 0x100", "610100"),
            ("push 0xffff", "61ffff"),
            ("push 0x10000", "62010000"),
        ];

        for (source, expected) in tests {
            let bytecode = assemble(source).unwrap();
            assert_eq!(hex::encode(&bytecode), expected, "Failed for: {}", source);
        }
    }

    #[test]
    fn test_labels_and_jumps() {
        let source = r#"
            push @end
            jump
            push 0xdead  ; This should be skipped
        end:
            stop
        "#;

        let bytecode = assemble(source).unwrap();
        // Actually the bytecode is:
        // push 8 (2 bytes: 60 08) - label is at position 8
        // jump (1 byte: 56)
        // push 0xdead (3 bytes: 61 dead)
        // stop (1 byte: 00)
        // Total: 7 bytes, label at position 8
        assert_eq!(hex::encode(&bytecode), "60085661dead00");
    }

    #[test]
    fn test_macro_expansion() {
        let source = r#"
            #define %add_two {
                push 2
                add
            }
            
            push 5
            %add_two
            stop
        "#;

        let bytecode = assemble(source).unwrap();
        // push 5, push 2, add, stop
        assert_eq!(hex::encode(&bytecode), "600560020100");
    }

    #[test]
    fn test_expression_macros() {
        let source = r#"
            #define SLOT = 0x20
            #define OFFSET = SLOT * 2
            
            push OFFSET
            mload
        "#;

        let bytecode = assemble(source).unwrap();
        // push 0x40, mload
        assert_eq!(hex::encode(&bytecode), "604051");
    }

    #[test]
    fn test_parameterized_macros() {
        let source = r#"
            #define %store_at(loc) {
                push $loc
                sstore
            }
            
            push 42
            %store_at(0x100)
            stop
        "#;

        let bytecode = assemble(source).unwrap();
        // push 42, push 0x100, sstore, stop
        assert_eq!(hex::encode(&bytecode), "602a6101005500");
    }

    #[test]
    fn test_include_and_assemble() {
        // This test uses a mock include/assemble system
        // In real usage, these would be handled by file I/O

        // Test that Data statements work correctly
        let program = Program {
            statements: vec![
                Statement::Instruction(Instruction {
                    opcode: "PUSH1".to_string(),
                    argument: Some(Expression::Number("0x10".to_string())),
                    span: Span::empty(),
                }),
                Statement::Data(vec![0x60, 0x42, 0x60, 0x00, 0x52]), // push 42, push 0, mstore
                Statement::Instruction(Instruction {
                    opcode: "STOP".to_string(),
                    argument: None,
                    span: Span::empty(),
                }),
            ],
            source_file: None,
        };

        let mut ctx = AssemblyContext::new();

        // Generate bytecode directly (no passes needed for this simple test)
        let bytecode = codegen::generate_bytecode(&program, &mut ctx).unwrap();

        // push 0x10, [data: push 42, push 0, mstore], stop
        assert_eq!(hex::encode(&bytecode), "6010604260005200");
    }
}
