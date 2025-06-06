//! EVM Bytecode Disassembler
//!
//! This crate provides a disassembler for EVM bytecode that produces
//! assembly code compatible with the geas syntax.

use std::fmt::Write;

use evm_asm_evm::{get_opcode_by_value, Fork};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DisassemblerError {
    #[error("Invalid bytecode at offset {offset}: {reason}")]
    InvalidBytecode { offset: usize, reason: String },

    #[error("Format error: {0}")]
    FormatError(#[from] std::fmt::Error),
}

pub type DisassemblerResult<T> = Result<T, DisassemblerError>;

/// Options for controlling disassembly output
#[derive(Default, Clone, Debug)]
pub struct DisassemblyOptions {
    /// Show program counter (hex offset) for each instruction
    pub show_pc: bool,

    /// Use uppercase for instruction names
    pub uppercase: bool,

    /// Add blank lines between logical blocks (after jumps, before jump destinations, etc.)
    pub show_blocks: bool,

    /// Target fork for instruction set
    pub target_fork: Fork,
}

/// Disassembler for EVM bytecode
pub struct Disassembler {
    options: DisassemblyOptions,
}

impl Disassembler {
    /// Create a new disassembler with default options
    pub fn new() -> Self {
        Self {
            options: DisassemblyOptions::default(),
        }
    }

    /// Create a new disassembler with custom options
    pub fn with_options(options: DisassemblyOptions) -> Self {
        Self { options }
    }

    /// Disassemble bytecode into assembly text
    pub fn disassemble(&self, bytecode: &[u8]) -> DisassemblerResult<String> {
        let mut output = String::new();
        let mut pc = 0;
        let mut prev_was_terminator = false;

        while pc < bytecode.len() {
            let opcode_byte = bytecode[pc];

            // Check if we need a blank line for block separation
            if self.options.show_blocks && pc > 0 {
                let should_blank = if let Some(opcode_name) = get_opcode_by_value(opcode_byte) {
                    // Add blank line before JUMPDEST
                    opcode_name == "JUMPDEST" || prev_was_terminator
                } else {
                    false
                };

                if should_blank {
                    writeln!(&mut output)?;
                }
            }

            // Show program counter if requested
            if self.options.show_pc {
                write!(&mut output, "{:04x}: ", pc)?;
            }

            // Handle the opcode
            if let Some(opcode_name) = get_opcode_by_value(opcode_byte) {
                let formatted_name = if self.options.uppercase {
                    opcode_name.to_uppercase()
                } else {
                    opcode_name.to_lowercase()
                };

                write!(&mut output, "{}", formatted_name)?;

                // Handle PUSH instructions with immediate data
                if opcode_name.starts_with("PUSH") && opcode_name.len() > 4 {
                    let push_size = opcode_name[4..].parse::<usize>().unwrap_or(0);
                    if push_size > 0 {
                        // Check if we have enough bytes for the push data
                        if pc + push_size >= bytecode.len() {
                            // Truncated PUSH at end of bytecode
                            write!(&mut output, " #truncated[")?;
                            for i in 1..=(bytecode.len() - pc - 1) {
                                if i > 1 {
                                    write!(&mut output, " ")?;
                                }
                                write!(&mut output, "{:02x}", bytecode[pc + i])?;
                            }
                            write!(&mut output, "]")?;
                            pc = bytecode.len(); // End of bytecode
                        } else {
                            // Normal PUSH with full data
                            write!(&mut output, " 0x")?;
                            for i in 1..=push_size {
                                write!(&mut output, "{:02x}", bytecode[pc + i])?;
                            }
                            pc += push_size;
                        }
                    }
                }

                writeln!(&mut output)?;

                // Track terminators for block separation
                prev_was_terminator = matches!(
                    opcode_name,
                    "STOP" | "RETURN" | "REVERT" | "INVALID" | "SELFDESTRUCT" | "JUMP" | "JUMPI"
                );
            } else {
                // Unknown opcode
                writeln!(&mut output, "#invalid 0x{:02x}", opcode_byte)?;
                prev_was_terminator = false;
            }

            pc += 1;
        }

        Ok(output)
    }

    /// Disassemble bytecode and return a vector of instructions
    pub fn disassemble_to_instructions(
        &self,
        bytecode: &[u8],
    ) -> DisassemblerResult<Vec<Instruction>> {
        let mut instructions = Vec::new();
        let mut pc = 0;

        while pc < bytecode.len() {
            let offset = pc;
            let opcode_byte = bytecode[pc];

            if let Some(opcode_name) = get_opcode_by_value(opcode_byte) {
                let mut instruction = Instruction {
                    offset,
                    opcode: opcode_name.to_string(),
                    immediate_data: None,
                };

                // Handle PUSH instructions
                if opcode_name.starts_with("PUSH") && opcode_name.len() > 4 {
                    let push_size = opcode_name[4..].parse::<usize>().unwrap_or(0);
                    if push_size > 0 {
                        if pc + push_size >= bytecode.len() {
                            // Truncated PUSH
                            let available = bytecode.len() - pc - 1;
                            if available > 0 {
                                instruction.immediate_data = Some(bytecode[pc + 1..].to_vec());
                            }
                            pc = bytecode.len();
                        } else {
                            // Normal PUSH
                            instruction.immediate_data =
                                Some(bytecode[pc + 1..=pc + push_size].to_vec());
                            pc += push_size;
                        }
                    }
                }

                instructions.push(instruction);
            } else {
                instructions.push(Instruction {
                    offset,
                    opcode: format!("#invalid[0x{:02x}]", opcode_byte),
                    immediate_data: None,
                });
            }

            pc += 1;
        }

        Ok(instructions)
    }
}

/// Represents a disassembled instruction
#[derive(Debug, Clone, PartialEq)]
pub struct Instruction {
    /// Offset in the original bytecode
    pub offset: usize,

    /// Opcode name (e.g., "PUSH1", "ADD", "JUMPDEST")
    pub opcode: String,

    /// Immediate data for PUSH instructions
    pub immediate_data: Option<Vec<u8>>,
}

impl Instruction {
    /// Get the total size of this instruction in bytes
    pub fn size(&self) -> usize {
        1 + self.immediate_data.as_ref().map(|d| d.len()).unwrap_or(0)
    }

    /// Format the instruction as assembly text
    pub fn to_assembly(&self, uppercase: bool) -> String {
        let opcode = if uppercase {
            self.opcode.to_uppercase()
        } else {
            self.opcode.to_lowercase()
        };

        if let Some(data) = &self.immediate_data {
            format!("{} 0x{}", opcode, hex::encode(data))
        } else {
            opcode
        }
    }
}

impl Default for Disassembler {
    fn default() -> Self {
        Self::new()
    }
}

/// Convenience function to disassemble bytecode with default options
pub fn disassemble(bytecode: &[u8]) -> DisassemblerResult<String> {
    let disassembler = Disassembler::new();
    disassembler.disassemble(bytecode)
}

/// Convenience function to disassemble hex string with default options
pub fn disassemble_hex(hex_string: &str) -> DisassemblerResult<String> {
    let hex_string = hex_string.trim_start_matches("0x");
    let bytecode = hex::decode(hex_string).map_err(|e| DisassemblerError::InvalidBytecode {
        offset: 0,
        reason: format!("Invalid hex: {}", e),
    })?;
    disassemble(&bytecode)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_disassembly() {
        let bytecode = hex::decode("600160020100").unwrap();
        let result = disassemble(&bytecode).unwrap();
        assert_eq!(result.trim(), "push1 0x01\npush1 0x02\nadd\nstop");
    }

    #[test]
    fn test_push_instructions() {
        let tests = vec![
            ("6000", "push1 0x00"),
            ("60ff", "push1 0xff"),
            ("610100", "push2 0x0100"),
            ("61ffff", "push2 0xffff"),
            ("62010000", "push3 0x010000"),
        ];

        for (hex, expected) in tests {
            let bytecode = hex::decode(hex).unwrap();
            let result = disassemble(&bytecode).unwrap();
            assert_eq!(result.trim(), expected);
        }
    }

    #[test]
    fn test_with_program_counter() {
        let bytecode = hex::decode("600160020100").unwrap();
        let options = DisassemblyOptions {
            show_pc: true,
            ..Default::default()
        };
        let disassembler = Disassembler::with_options(options);
        let result = disassembler.disassemble(&bytecode).unwrap();

        let expected = "0000: push1 0x01\n0002: push1 0x02\n0004: add\n0005: stop\n";
        assert_eq!(result, expected);
    }

    #[test]
    fn test_uppercase() {
        let bytecode = hex::decode("600160020100").unwrap();
        let options = DisassemblyOptions {
            uppercase: true,
            ..Default::default()
        };
        let disassembler = Disassembler::with_options(options);
        let result = disassembler.disassemble(&bytecode).unwrap();

        assert_eq!(result.trim(), "PUSH1 0x01\nPUSH1 0x02\nADD\nSTOP");
    }

    #[test]
    fn test_block_separation() {
        let bytecode = hex::decode("60085661dead00").unwrap();
        let options = DisassemblyOptions {
            show_blocks: true,
            ..Default::default()
        };
        let disassembler = Disassembler::with_options(options);
        let result = disassembler.disassemble(&bytecode).unwrap();

        // Should have blank line after jump and before stop
        let lines: Vec<_> = result.lines().collect();
        assert_eq!(lines[0], "push1 0x08");
        assert_eq!(lines[1], "jump");
        assert_eq!(lines[2], "");
        assert_eq!(lines[3], "push2 0xdead");
        assert_eq!(lines[4], "stop");
    }

    #[test]
    fn test_truncated_push() {
        let bytecode = hex::decode("61ff").unwrap(); // PUSH2 with only 1 byte
        let result = disassemble(&bytecode).unwrap();
        assert_eq!(result.trim(), "push2 #truncated[ff]");
    }

    #[test]
    fn test_invalid_opcode() {
        let bytecode = hex::decode("60ff0c").unwrap(); // 0x0c is not assigned to any opcode
        let result = disassemble(&bytecode).unwrap();
        assert_eq!(result.trim(), "push1 0xff\n#invalid 0x0c");
    }

    #[test]
    fn test_instruction_list() {
        let bytecode = hex::decode("600160020100").unwrap();
        let disassembler = Disassembler::new();
        let instructions = disassembler.disassemble_to_instructions(&bytecode).unwrap();

        assert_eq!(instructions.len(), 4);
        assert_eq!(instructions[0].offset, 0);
        assert_eq!(instructions[0].opcode, "PUSH1");
        assert_eq!(instructions[0].immediate_data, Some(vec![0x01]));
        assert_eq!(instructions[0].size(), 2);

        assert_eq!(instructions[2].offset, 4);
        assert_eq!(instructions[2].opcode, "ADD");
        assert_eq!(instructions[2].immediate_data, None);
        assert_eq!(instructions[2].size(), 1);
    }
}
