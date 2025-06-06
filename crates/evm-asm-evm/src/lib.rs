//! EVM opcode definitions and utilities
//!
//! This module contains information about EVM opcodes, their properties,
//! and which forks they were introduced or removed in.

use std::collections::HashMap;
use std::str::FromStr;

use once_cell::sync::Lazy;

/// Information about an EVM opcode
#[derive(Debug, Clone)]
pub struct OpcodeInfo {
    /// The opcode byte value
    pub opcode: u8,
    /// Human-readable name
    pub name: &'static str,
    /// Number of stack items consumed
    pub inputs: u8,
    /// Number of stack items produced
    pub outputs: u8,
    /// Gas cost (simplified - actual cost may be dynamic)
    pub gas: u16,
    /// Fork where this opcode was introduced
    pub since: Fork,
    /// Fork where this opcode was removed (if any)
    pub until: Option<Fork>,
    /// Brief description
    pub description: &'static str,
    /// Detailed argument information
    pub args_description: Option<&'static str>,
    /// Gas calculation formula (if dynamic)
    pub gas_calculation: Option<&'static str>,
    /// Additional notes or warnings
    pub notes: Option<&'static str>,
}

/// EVM fork names
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Fork {
    Frontier,
    Homestead,
    TangerineWhistle,
    SpuriousDragon,
    Byzantium,
    Constantinople,
    Petersburg,
    Istanbul,
    Berlin,
    London,
    ArrowGlacier,
    GrayGlacier,
    Paris,
    Shanghai,
    Cancun,
    Prague,
}

impl Default for Fork {
    fn default() -> Self {
        Fork::Shanghai // Default to Shanghai which includes most common opcodes
    }
}

impl FromStr for Fork {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "frontier" => Ok(Fork::Frontier),
            "homestead" => Ok(Fork::Homestead),
            "tangerine" | "tangerinewhistle" => Ok(Fork::TangerineWhistle),
            "spurious" | "spuriousdragon" => Ok(Fork::SpuriousDragon),
            "byzantium" => Ok(Fork::Byzantium),
            "constantinople" => Ok(Fork::Constantinople),
            "petersburg" => Ok(Fork::Petersburg),
            "istanbul" => Ok(Fork::Istanbul),
            "berlin" => Ok(Fork::Berlin),
            "london" => Ok(Fork::London),
            "arrow" | "arrowglacier" => Ok(Fork::ArrowGlacier),
            "gray" | "grayglacier" => Ok(Fork::GrayGlacier),
            "paris" | "merge" => Ok(Fork::Paris),
            "shanghai" => Ok(Fork::Shanghai),
            "cancun" => Ok(Fork::Cancun),
            "prague" => Ok(Fork::Prague),
            _ => Err(()),
        }
    }
}

/// Helper macro to create opcode info with default None fields
macro_rules! opcode {
    (
        $opcode:expr,
        $name:expr,
        $inputs:expr,
        $outputs:expr,
        $gas:expr,
        $since:expr,
        $until:expr,
        $desc:expr
    ) => {
        OpcodeInfo {
            opcode: $opcode,
            name: $name,
            inputs: $inputs,
            outputs: $outputs,
            gas: $gas,
            since: $since,
            until: $until,
            description: $desc,
            args_description: None,
            gas_calculation: None,
            notes: None,
        }
    };
    (
        $opcode:expr,
        $name:expr,
        $inputs:expr,
        $outputs:expr,
        $gas:expr,
        $since:expr,
        $until:expr,
        $desc:expr,
        $args:expr,
        $gas_calc:expr,
        $notes:expr
    ) => {
        OpcodeInfo {
            opcode: $opcode,
            name: $name,
            inputs: $inputs,
            outputs: $outputs,
            gas: $gas,
            since: $since,
            until: $until,
            description: $desc,
            args_description: $args,
            gas_calculation: $gas_calc,
            notes: $notes,
        }
    };
}

/// Global opcode table
pub static OPCODES: Lazy<HashMap<String, OpcodeInfo>> = Lazy::new(|| {
    let mut opcodes = HashMap::new();

    // Stack operations
    opcodes.insert(
        "PUSH0".to_string(),
        OpcodeInfo {
            opcode: 0x5f,
            name: "PUSH0",
            inputs: 0,
            outputs: 1,
            gas: 2,
            since: Fork::Shanghai,
            until: None,
            description: "Push zero onto the stack",
            args_description: None,
            gas_calculation: None,
            notes: Some("More efficient than PUSH1 0x00"),
        },
    );

    for i in 1..=32 {
        opcodes.insert(
            format!("PUSH{}", i),
            OpcodeInfo {
                opcode: 0x60 + i - 1,
                name: Box::leak(format!("PUSH{}", i).into_boxed_str()),
                inputs: 0,
                outputs: 1,
                gas: 3,
                since: Fork::Frontier,
                until: None,
                description: Box::leak(format!("Push {} byte item onto stack", i).into_boxed_str()),
                args_description: Some(Box::leak(
                    format!(
                        "Requires {} byte{} immediate value after opcode",
                        i,
                        if i > 1 { "s" } else { "" }
                    )
                    .into_boxed_str(),
                )),
                gas_calculation: None,
                notes: None,
            },
        );
    }

    opcodes.insert(
        "POP".to_string(),
        OpcodeInfo {
            opcode: 0x50,
            name: "POP",
            inputs: 1,
            outputs: 0,
            gas: 2,
            since: Fork::Frontier,
            until: None,
            description: "Remove item from stack",
            args_description: Some("Pops: value"),
            gas_calculation: None,
            notes: None,
        },
    );

    for i in 1..=16 {
        opcodes.insert(
            format!("DUP{}", i),
            OpcodeInfo {
                opcode: 0x80 + i - 1,
                name: Box::leak(format!("DUP{}", i).into_boxed_str()),
                inputs: i,
                outputs: i + 1,
                gas: 3,
                since: Fork::Frontier,
                until: None,
                description: Box::leak(format!("Duplicate {}th stack item", i).into_boxed_str()),
                args_description: None,
                gas_calculation: None,
                notes: None,
            },
        );

        opcodes.insert(
            format!("SWAP{}", i),
            OpcodeInfo {
                opcode: 0x90 + i - 1,
                name: Box::leak(format!("SWAP{}", i).into_boxed_str()),
                inputs: i + 1,
                outputs: i + 1,
                gas: 3,
                since: Fork::Frontier,
                until: None,
                description: Box::leak(
                    format!("Exchange 1st and {}th stack items", i + 1).into_boxed_str(),
                ),
                args_description: None,
                gas_calculation: None,
                notes: None,
            },
        );
    }

    // Arithmetic operations
    opcodes.insert(
        "ADD".to_string(),
        OpcodeInfo {
            opcode: 0x01,
            name: "ADD",
            inputs: 2,
            outputs: 1,
            gas: 3,
            since: Fork::Frontier,
            until: None,
            description: "Addition operation",
            args_description: Some("Inputs: a, b | Output: a + b"),
            gas_calculation: None,
            notes: Some("Result is mod 2^256"),
        },
    );

    opcodes.insert(
        "SUB".to_string(),
        OpcodeInfo {
            opcode: 0x03,
            name: "SUB",
            inputs: 2,
            outputs: 1,
            gas: 3,
            since: Fork::Frontier,
            until: None,
            description: "Subtraction operation",
            args_description: Some("Inputs: a, b | Output: a - b"),
            gas_calculation: None,
            notes: Some("Result is mod 2^256"),
        },
    );

    opcodes.insert(
        "MUL".to_string(),
        OpcodeInfo {
            opcode: 0x02,
            name: "MUL",
            inputs: 2,
            outputs: 1,
            gas: 5,
            since: Fork::Frontier,
            until: None,
            description: "Multiplication operation",
            args_description: Some("Inputs: a, b | Output: a * b"),
            gas_calculation: None,
            notes: Some("Result is mod 2^256"),
        },
    );

    opcodes.insert(
        "DIV".to_string(),
        OpcodeInfo {
            opcode: 0x04,
            name: "DIV",
            inputs: 2,
            outputs: 1,
            gas: 5,
            since: Fork::Frontier,
            until: None,
            description: "Integer division operation",
            args_description: Some("Inputs: a, b | Output: a / b"),
            gas_calculation: None,
            notes: Some("Division by zero returns 0"),
        },
    );

    // Bitwise operations
    opcodes.insert(
        "AND".to_string(),
        opcode!(
            0x16,
            "AND",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Bitwise AND operation",
            Some("Inputs: a, b | Output: a & b"),
            None,
            None
        ),
    );

    opcodes.insert(
        "OR".to_string(),
        opcode!(
            0x17,
            "OR",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Bitwise OR operation",
            Some("Inputs: a, b | Output: a | b"),
            None,
            None
        ),
    );

    opcodes.insert(
        "XOR".to_string(),
        opcode!(
            0x18,
            "XOR",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Bitwise XOR operation",
            Some("Inputs: a, b | Output: a ^ b"),
            None,
            None
        ),
    );

    opcodes.insert(
        "NOT".to_string(),
        opcode!(
            0x19,
            "NOT",
            1,
            1,
            3,
            Fork::Frontier,
            None,
            "Bitwise NOT operation",
            Some("Input: a | Output: ~a"),
            None,
            None
        ),
    );

    opcodes.insert(
        "BYTE".to_string(),
        opcode!(
            0x1a,
            "BYTE",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Retrieve single byte from word",
            Some("Inputs: index, value | Output: byte at index from value"),
            None,
            Some("Returns 0 if index >= 32")
        ),
    );

    opcodes.insert(
        "SHL".to_string(),
        opcode!(
            0x1b,
            "SHL",
            2,
            1,
            3,
            Fork::Constantinople,
            None,
            "Shift left",
            Some("Inputs: shift, value | Output: value << shift"),
            None,
            Some("Shift amount is in bits")
        ),
    );

    opcodes.insert(
        "SHR".to_string(),
        opcode!(
            0x1c,
            "SHR",
            2,
            1,
            3,
            Fork::Constantinople,
            None,
            "Logical shift right",
            Some("Inputs: shift, value | Output: value >> shift"),
            None,
            Some("Shift amount is in bits, fills with zeros")
        ),
    );

    opcodes.insert(
        "SAR".to_string(),
        opcode!(
            0x1d,
            "SAR",
            2,
            1,
            3,
            Fork::Constantinople,
            None,
            "Arithmetic shift right",
            Some("Inputs: shift, value | Output: value >> shift (signed)"),
            None,
            Some("Preserves sign bit")
        ),
    );

    // Comparison & Logic
    opcodes.insert(
        "LT".to_string(),
        opcode!(
            0x10,
            "LT",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Less-than comparison",
            Some("Inputs: a, b | Output: 1 if a < b, 0 otherwise"),
            None,
            None
        ),
    );

    opcodes.insert(
        "GT".to_string(),
        opcode!(
            0x11,
            "GT",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Greater-than comparison",
            Some("Inputs: a, b | Output: 1 if a > b, 0 otherwise"),
            None,
            None
        ),
    );

    opcodes.insert(
        "SLT".to_string(),
        opcode!(
            0x12,
            "SLT",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Signed less-than comparison",
            Some("Inputs: a, b | Output: 1 if a < b (signed), 0 otherwise"),
            None,
            None
        ),
    );

    opcodes.insert(
        "SGT".to_string(),
        opcode!(
            0x13,
            "SGT",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Signed greater-than comparison",
            Some("Inputs: a, b | Output: 1 if a > b (signed), 0 otherwise"),
            None,
            None
        ),
    );

    opcodes.insert(
        "EQ".to_string(),
        opcode!(
            0x14,
            "EQ",
            2,
            1,
            3,
            Fork::Frontier,
            None,
            "Equality comparison",
            Some("Inputs: a, b | Output: 1 if a == b, 0 otherwise"),
            None,
            None
        ),
    );

    opcodes.insert(
        "ISZERO".to_string(),
        opcode!(
            0x15,
            "ISZERO",
            1,
            1,
            3,
            Fork::Frontier,
            None,
            "Check if equal to zero",
            Some("Input: a | Output: 1 if a == 0, 0 otherwise"),
            None,
            None
        ),
    );

    // Memory operations
    opcodes.insert(
        "MLOAD".to_string(),
        OpcodeInfo {
            opcode: 0x51,
            name: "MLOAD",
            inputs: 1,
            outputs: 1,
            gas: 3,
            since: Fork::Frontier,
            until: None,
            description: "Load word from memory",
            args_description: Some("Input: offset | Output: value"),
            gas_calculation: Some("3 + memory_expansion_cost"),
            notes: Some("Reads 32 bytes starting at offset"),
        },
    );

    opcodes.insert(
        "MSTORE".to_string(),
        OpcodeInfo {
            opcode: 0x52,
            name: "MSTORE",
            inputs: 2,
            outputs: 0,
            gas: 3,
            since: Fork::Frontier,
            until: None,
            description: "Save word to memory",
            args_description: Some("Inputs: offset, value"),
            gas_calculation: Some("3 + memory_expansion_cost"),
            notes: Some("Writes 32 bytes starting at offset"),
        },
    );

    // Storage operations
    opcodes.insert(
        "SLOAD".to_string(),
        OpcodeInfo {
            opcode: 0x54,
            name: "SLOAD",
            inputs: 1,
            outputs: 1,
            gas: 800,
            since: Fork::Frontier,
            until: None,
            description: "Load word from storage",
            args_description: Some("Input: key | Output: value"),
            gas_calculation: Some("2100 (cold) or 100 (warm) since Berlin"),
            notes: Some("Gas cost depends on access list and prior access"),
        },
    );

    opcodes.insert(
        "SSTORE".to_string(),
        OpcodeInfo {
            opcode: 0x55,
            name: "SSTORE",
            inputs: 2,
            outputs: 0,
            gas: 20000,
            since: Fork::Frontier,
            until: None,
            description: "Save word to storage",
            args_description: Some("Inputs: key, value"),
            gas_calculation: Some("20000 (set), 5000 (reset), 2900 (unchanged) + cold/warm costs"),
            notes: Some("Gas refunds possible when clearing storage"),
        },
    );

    // Flow control
    opcodes.insert(
        "JUMP".to_string(),
        opcode!(
            0x56,
            "JUMP",
            1,
            0,
            8,
            Fork::Frontier,
            None,
            "Alter the program counter",
            Some("Input: destination | Jumps to destination if valid JUMPDEST"),
            None,
            Some("Destination must be a JUMPDEST instruction")
        ),
    );

    opcodes.insert(
        "JUMPI".to_string(),
        opcode!(
            0x57,
            "JUMPI",
            2,
            0,
            10,
            Fork::Frontier,
            None,
            "Conditionally alter the program counter",
            Some("Inputs: destination, condition | Jumps if condition != 0"),
            None,
            Some("Destination must be a JUMPDEST instruction")
        ),
    );

    opcodes.insert(
        "JUMPDEST".to_string(),
        opcode!(
            0x5b,
            "JUMPDEST",
            0,
            0,
            1,
            Fork::Frontier,
            None,
            "Mark a valid destination for jumps"
        ),
    );

    // More arithmetic operations
    opcodes.insert(
        "MOD".to_string(),
        opcode!(
            0x06,
            "MOD",
            2,
            1,
            5,
            Fork::Frontier,
            None,
            "Modulo operation",
            Some("Inputs: a, b | Output: a % b"),
            None,
            Some("Result is 0 if b is 0")
        ),
    );

    opcodes.insert(
        "SMOD".to_string(),
        opcode!(
            0x07,
            "SMOD",
            2,
            1,
            5,
            Fork::Frontier,
            None,
            "Signed modulo operation",
            Some("Inputs: a, b | Output: a % b (signed)"),
            None,
            Some("Result is 0 if b is 0")
        ),
    );

    opcodes.insert(
        "ADDMOD".to_string(),
        opcode!(
            0x08,
            "ADDMOD",
            3,
            1,
            8,
            Fork::Frontier,
            None,
            "Addition modulo operation",
            Some("Inputs: a, b, n | Output: (a + b) % n"),
            None,
            Some("Result is 0 if n is 0")
        ),
    );

    opcodes.insert(
        "MULMOD".to_string(),
        opcode!(
            0x09,
            "MULMOD",
            3,
            1,
            8,
            Fork::Frontier,
            None,
            "Multiplication modulo operation",
            Some("Inputs: a, b, n | Output: (a * b) % n"),
            None,
            Some("Result is 0 if n is 0")
        ),
    );

    opcodes.insert(
        "EXP".to_string(),
        opcode!(
            0x0a,
            "EXP",
            2,
            1,
            10,
            Fork::Frontier,
            None,
            "Exponential operation",
            Some("Inputs: base, exponent | Output: base ^ exponent"),
            Some("10 + 50 * byte_size_of(exponent)"),
            Some("Result is mod 2^256")
        ),
    );

    opcodes.insert(
        "SIGNEXTEND".to_string(),
        opcode!(
            0x0b,
            "SIGNEXTEND",
            2,
            1,
            5,
            Fork::Frontier,
            None,
            "Sign extend operation",
            Some("Inputs: byte_size, value | Output: sign extended value"),
            None,
            Some("Extends sign bit of byte_size'th byte")
        ),
    );

    // Environmental information
    opcodes.insert(
        "ADDRESS".to_string(),
        opcode!(
            0x30,
            "ADDRESS",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get address of currently executing account",
            Some("Output: current contract address"),
            None,
            None
        ),
    );

    opcodes.insert(
        "BALANCE".to_string(),
        opcode!(
            0x31,
            "BALANCE",
            1,
            1,
            700,
            Fork::Frontier,
            None,
            "Get balance of account",
            Some("Input: address | Output: balance in wei"),
            Some("2600 (cold) or 100 (warm) since Berlin"),
            None
        ),
    );

    opcodes.insert(
        "ORIGIN".to_string(),
        opcode!(
            0x32,
            "ORIGIN",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get transaction origin",
            Some("Output: address that initiated the transaction"),
            None,
            None
        ),
    );

    opcodes.insert(
        "CALLER".to_string(),
        opcode!(
            0x33,
            "CALLER",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get caller address",
            Some("Output: address of the account that started this execution"),
            None,
            None
        ),
    );

    opcodes.insert(
        "CALLVALUE".to_string(),
        opcode!(
            0x34,
            "CALLVALUE",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get deposited value by the instruction/transaction responsible for this execution",
            Some("Output: wei value sent with this call"),
            None,
            None
        ),
    );

    opcodes.insert(
        "CALLDATALOAD".to_string(),
        opcode!(
            0x35,
            "CALLDATALOAD",
            1,
            1,
            3,
            Fork::Frontier,
            None,
            "Get input data of current environment",
            Some("Input: offset | Output: 32 bytes of calldata starting at offset"),
            None,
            Some("Pads with zeros if reading past end of calldata")
        ),
    );

    opcodes.insert(
        "CALLDATASIZE".to_string(),
        opcode!(
            0x36,
            "CALLDATASIZE",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get size of input data in current environment",
            Some("Output: size of calldata in bytes"),
            None,
            None
        ),
    );

    opcodes.insert(
        "CALLDATACOPY".to_string(),
        opcode!(
            0x37,
            "CALLDATACOPY",
            3,
            0,
            3,
            Fork::Frontier,
            None,
            "Copy input data to memory",
            Some(
                "Inputs: destOffset, offset, size | Copies calldata[offset:offset+size] to \
                 memory[destOffset:]"
            ),
            Some("3 + 3 * (size + 31) / 32 + memory_expansion_cost"),
            None
        ),
    );

    opcodes.insert(
        "CODESIZE".to_string(),
        opcode!(
            0x38,
            "CODESIZE",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get size of code running in current environment",
            Some("Output: size of the current contract's code in bytes"),
            None,
            None
        ),
    );

    opcodes.insert(
        "CODECOPY".to_string(),
        opcode!(
            0x39,
            "CODECOPY",
            3,
            0,
            3,
            Fork::Frontier,
            None,
            "Copy code to memory",
            Some(
                "Inputs: destOffset, offset, size | Copies code[offset:offset+size] to \
                 memory[destOffset:]"
            ),
            Some("3 + 3 * (size + 31) / 32 + memory_expansion_cost"),
            None
        ),
    );

    // Block information
    opcodes.insert(
        "TIMESTAMP".to_string(),
        opcode!(
            0x42,
            "TIMESTAMP",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get the block's timestamp",
            Some("Output: current block timestamp in seconds since epoch"),
            None,
            None
        ),
    );

    opcodes.insert(
        "CHAINID".to_string(),
        opcode!(
            0x46,
            "CHAINID",
            0,
            1,
            2,
            Fork::Istanbul,
            None,
            "Get the chain ID",
            Some("Output: chain ID (1 for mainnet, 11155111 for Sepolia, etc.)"),
            None,
            None
        ),
    );

    // System operations
    opcodes.insert(
        "STOP".to_string(),
        opcode!(
            0x00,
            "STOP",
            0,
            0,
            0,
            Fork::Frontier,
            None,
            "Halts execution"
        ),
    );

    opcodes.insert(
        "RETURN".to_string(),
        opcode!(
            0xf3,
            "RETURN",
            2,
            0,
            0,
            Fork::Frontier,
            None,
            "Halt execution returning output data",
            Some("Inputs: offset, size | Returns memory[offset:offset+size]"),
            Some("gas + memory_expansion_cost"),
            None
        ),
    );

    opcodes.insert(
        "REVERT".to_string(),
        opcode!(
            0xfd,
            "REVERT",
            2,
            0,
            0,
            Fork::Byzantium,
            None,
            "Halt execution reverting state changes",
            Some("Inputs: offset, size | Reverts with memory[offset:offset+size]"),
            Some("gas + memory_expansion_cost"),
            Some("All state changes are reverted, remaining gas is refunded")
        ),
    );

    opcodes.insert(
        "SELFDESTRUCT".to_string(),
        opcode!(
            0xff,
            "SELFDESTRUCT",
            1,
            0,
            5000,
            Fork::Frontier,
            Some(Fork::Cancun),
            "Destroy contract and send funds (deprecated)",
            Some("Input: recipient address | Sends all ETH to recipient"),
            Some("5000 + 25000 if recipient doesn't exist"),
            Some("Deprecated in Cancun, replaced by SENDALL")
        ),
    );

    opcodes.insert(
        "SENDALL".to_string(),
        opcode!(
            0xff,
            "SENDALL",
            1,
            0,
            5000,
            Fork::Cancun,
            None,
            "Send all funds to address",
            Some("Input: recipient address | Sends all ETH to recipient"),
            None,
            Some("Replacement for SELFDESTRUCT, no longer destroys contract")
        ),
    );

    // Additional missing opcodes

    // Block information
    opcodes.insert(
        "BLOCKHASH".to_string(),
        opcode!(
            0x40,
            "BLOCKHASH",
            1,
            1,
            20,
            Fork::Frontier,
            None,
            "Get hash of specific block",
            Some("Input: block number | Output: hash of the given block"),
            None,
            Some("Only works for 256 most recent blocks")
        ),
    );

    opcodes.insert(
        "COINBASE".to_string(),
        opcode!(
            0x41,
            "COINBASE",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get current block's beneficiary address",
            Some("Output: miner/validator address"),
            None,
            None
        ),
    );

    opcodes.insert(
        "NUMBER".to_string(),
        opcode!(
            0x43,
            "NUMBER",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get current block number",
            Some("Output: current block number"),
            None,
            None
        ),
    );

    opcodes.insert(
        "DIFFICULTY".to_string(),
        opcode!(
            0x44,
            "DIFFICULTY",
            0,
            1,
            2,
            Fork::Frontier,
            Some(Fork::Paris),
            "Get current block difficulty",
            Some("Output: current block difficulty"),
            None,
            Some("Replaced by PREVRANDAO in Paris")
        ),
    );

    opcodes.insert(
        "PREVRANDAO".to_string(),
        opcode!(
            0x44,
            "PREVRANDAO",
            0,
            1,
            2,
            Fork::Paris,
            None,
            "Get previous block's randomness",
            Some("Output: previous block's RANDAO mix"),
            None,
            Some("Replacement for DIFFICULTY post-Merge")
        ),
    );

    opcodes.insert(
        "GASLIMIT".to_string(),
        opcode!(
            0x45,
            "GASLIMIT",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get current block's gas limit",
            Some("Output: block gas limit"),
            None,
            None
        ),
    );

    opcodes.insert(
        "BASEFEE".to_string(),
        opcode!(
            0x48,
            "BASEFEE",
            0,
            1,
            2,
            Fork::London,
            None,
            "Get current block's base fee",
            Some("Output: base fee per gas in wei"),
            None,
            Some("EIP-3198")
        ),
    );

    // Cancun opcodes
    opcodes.insert(
        "BLOBHASH".to_string(),
        opcode!(
            0x49,
            "BLOBHASH",
            1,
            1,
            3,
            Fork::Cancun,
            None,
            "Get versioned hash of a blob",
            Some("Input: blob index | Output: versioned hash"),
            None,
            Some("EIP-4844: Returns zero if index >= blob count")
        ),
    );

    opcodes.insert(
        "BLOBBASEFEE".to_string(),
        opcode!(
            0x4a,
            "BLOBBASEFEE",
            0,
            1,
            2,
            Fork::Cancun,
            None,
            "Get current block's blob base fee",
            Some("Output: blob base fee per gas in wei"),
            None,
            Some("EIP-7516")
        ),
    );

    // Environmental information continued
    opcodes.insert(
        "GASPRICE".to_string(),
        opcode!(
            0x3a,
            "GASPRICE",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get gas price of current transaction",
            Some("Output: gas price in wei"),
            None,
            None
        ),
    );

    opcodes.insert(
        "EXTCODESIZE".to_string(),
        opcode!(
            0x3b,
            "EXTCODESIZE",
            1,
            1,
            700,
            Fork::Frontier,
            None,
            "Get size of an account's code",
            Some("Input: address | Output: code size in bytes"),
            Some("2600 (cold) or 100 (warm) since Berlin"),
            None
        ),
    );

    opcodes.insert(
        "EXTCODECOPY".to_string(),
        opcode!(
            0x3c,
            "EXTCODECOPY",
            4,
            0,
            700,
            Fork::Frontier,
            None,
            "Copy an account's code to memory",
            Some("Inputs: address, destOffset, offset, size"),
            Some("2600 (cold) or 100 (warm) + 3 * (size + 31) / 32 + memory_expansion_cost"),
            None
        ),
    );

    opcodes.insert(
        "RETURNDATASIZE".to_string(),
        opcode!(
            0x3d,
            "RETURNDATASIZE",
            0,
            1,
            2,
            Fork::Byzantium,
            None,
            "Get size of output data from previous call",
            Some("Output: size of return data buffer"),
            None,
            None
        ),
    );

    opcodes.insert(
        "RETURNDATACOPY".to_string(),
        opcode!(
            0x3e,
            "RETURNDATACOPY",
            3,
            0,
            3,
            Fork::Byzantium,
            None,
            "Copy output data from previous call to memory",
            Some("Inputs: destOffset, offset, size"),
            Some("3 + 3 * (size + 31) / 32 + memory_expansion_cost"),
            Some("Reverts if offset + size > RETURNDATASIZE")
        ),
    );

    opcodes.insert(
        "EXTCODEHASH".to_string(),
        opcode!(
            0x3f,
            "EXTCODEHASH",
            1,
            1,
            700,
            Fork::Constantinople,
            None,
            "Get hash of an account's code",
            Some("Input: address | Output: keccak256 of account code"),
            Some("2600 (cold) or 100 (warm) since Berlin"),
            Some("Returns 0 for non-existent accounts, 0xc5d2...c35b for empty accounts")
        ),
    );

    opcodes.insert(
        "SELFBALANCE".to_string(),
        opcode!(
            0x47,
            "SELFBALANCE",
            0,
            1,
            5,
            Fork::Istanbul,
            None,
            "Get balance of currently executing account",
            Some("Output: current contract's balance in wei"),
            None,
            Some("Cheaper than BALANCE with ADDRESS")
        ),
    );

    // Memory operations continued
    opcodes.insert(
        "MSTORE8".to_string(),
        opcode!(
            0x53,
            "MSTORE8",
            2,
            0,
            3,
            Fork::Frontier,
            None,
            "Save byte to memory",
            Some("Inputs: offset, value | Stores least significant byte of value"),
            Some("3 + memory_expansion_cost"),
            None
        ),
    );

    opcodes.insert(
        "MSIZE".to_string(),
        opcode!(
            0x59,
            "MSIZE",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get size of active memory in bytes",
            Some("Output: highest accessed memory address + 1"),
            None,
            None
        ),
    );

    opcodes.insert(
        "GAS".to_string(),
        opcode!(
            0x5a,
            "GAS",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get amount of available gas",
            Some("Output: remaining gas"),
            None,
            Some("Returns gas remaining after this instruction")
        ),
    );

    opcodes.insert(
        "PC".to_string(),
        opcode!(
            0x58,
            "PC",
            0,
            1,
            2,
            Fork::Frontier,
            None,
            "Get current position in code",
            Some("Output: program counter before this instruction"),
            None,
            Some("Removed in recent proposals due to JUMPDEST analysis issues")
        ),
    );

    // Cancun memory operations
    opcodes.insert(
        "MCOPY".to_string(),
        opcode!(
            0x5e,
            "MCOPY",
            3,
            0,
            3,
            Fork::Cancun,
            None,
            "Copy memory areas",
            Some("Inputs: destOffset, offset, size | Copies memory[offset:offset+size] to memory[destOffset:]"),
            Some("3 + 3 * (size + 31) / 32 + memory_expansion_cost"),
            Some("EIP-5656: Handles overlapping regions correctly")
        ),
    );

    // Transient storage (Cancun)
    opcodes.insert(
        "TLOAD".to_string(),
        opcode!(
            0x5c,
            "TLOAD",
            1,
            1,
            100,
            Fork::Cancun,
            None,
            "Load word from transient storage",
            Some("Input: key | Output: value"),
            None,
            Some("EIP-1153: Transient storage is cleared after transaction")
        ),
    );

    opcodes.insert(
        "TSTORE".to_string(),
        opcode!(
            0x5d,
            "TSTORE",
            2,
            0,
            100,
            Fork::Cancun,
            None,
            "Save word to transient storage",
            Some("Inputs: key, value"),
            None,
            Some("EIP-1153: Transient storage is cleared after transaction")
        ),
    );

    // Logging
    for i in 0..=4 {
        opcodes.insert(
            format!("LOG{}", i),
            OpcodeInfo {
                opcode: 0xa0 + i,
                name: Box::leak(format!("LOG{}", i).into_boxed_str()),
                inputs: 2 + i,
                outputs: 0,
                gas: 375,
                since: Fork::Frontier,
                until: None,
                description: Box::leak(
                    format!(
                        "Append log record with {} topic{}",
                        i,
                        if i != 1 { "s" } else { "" }
                    )
                    .into_boxed_str(),
                ),
                args_description: Some(Box::leak(
                    format!(
                        "Inputs: offset, size{} | Logs memory[offset:offset+size]",
                        if i > 0 {
                            format!(
                                ", {} topic{}",
                                (0..i).map(|_| "topic").collect::<Vec<_>>().join(", "),
                                if i > 1 { "s" } else { "" }
                            )
                        } else {
                            String::new()
                        }
                    )
                    .into_boxed_str(),
                )),
                gas_calculation: Some(Box::leak(
                    format!("375 + {} * 375 + 8 * size + memory_expansion_cost", i)
                        .into_boxed_str(),
                )),
                notes: None,
            },
        );
    }

    // Contract creation and calls
    opcodes.insert(
        "CREATE".to_string(),
        opcode!(
            0xf0,
            "CREATE",
            3,
            1,
            32000,
            Fork::Frontier,
            None,
            "Create new contract",
            Some("Inputs: value, offset, size | Output: address of created contract"),
            Some("32000 + memory_expansion_cost + deployment_cost"),
            Some("Returns 0 on failure")
        ),
    );

    opcodes.insert(
        "CALL".to_string(),
        opcode!(
            0xf1,
            "CALL",
            7,
            1,
            700,
            Fork::Frontier,
            None,
            "Message-call into an account",
            Some("Inputs: gas, address, value, argsOffset, argsSize, retOffset, retSize | Output: success"),
            Some("Complex: see EIP-2929 for cold/warm costs"),
            Some("Returns 1 on success, 0 on failure")
        ),
    );

    opcodes.insert(
        "CALLCODE".to_string(),
        opcode!(
            0xf2,
            "CALLCODE",
            7,
            1,
            700,
            Fork::Frontier,
            None,
            "Message-call into this account with another account's code",
            Some("Inputs: gas, address, value, argsOffset, argsSize, retOffset, retSize | Output: success"),
            Some("Complex: see EIP-2929 for cold/warm costs"),
            Some("Deprecated in favor of DELEGATECALL")
        ),
    );

    opcodes.insert(
        "DELEGATECALL".to_string(),
        opcode!(
            0xf4,
            "DELEGATECALL",
            6,
            1,
            700,
            Fork::Homestead,
            None,
            "Message-call into this account with another account's code",
            Some(
                "Inputs: gas, address, argsOffset, argsSize, retOffset, retSize | Output: success"
            ),
            Some("Complex: see EIP-2929 for cold/warm costs"),
            Some("Preserves caller and callvalue unlike CALLCODE")
        ),
    );

    opcodes.insert(
        "CREATE2".to_string(),
        opcode!(
            0xf5,
            "CREATE2",
            4,
            1,
            32000,
            Fork::Constantinople,
            None,
            "Create new contract with deterministic address",
            Some("Inputs: value, offset, size, salt | Output: address of created contract"),
            Some("32000 + 6 * (size + 31) / 32 + memory_expansion_cost + deployment_cost"),
            Some("Address = keccak256(0xff ++ sender ++ salt ++ keccak256(init_code))[12:]")
        ),
    );

    opcodes.insert(
        "STATICCALL".to_string(),
        opcode!(
            0xfa,
            "STATICCALL",
            6,
            1,
            700,
            Fork::Byzantium,
            None,
            "Static message-call into an account",
            Some(
                "Inputs: gas, address, argsOffset, argsSize, retOffset, retSize | Output: success"
            ),
            Some("Complex: see EIP-2929 for cold/warm costs"),
            Some("Reverts on state modifications")
        ),
    );

    // Invalid opcode
    opcodes.insert(
        "INVALID".to_string(),
        opcode!(
            0xfe,
            "INVALID",
            0,
            0,
            0,
            Fork::Frontier,
            None,
            "Designated invalid instruction",
            Some("Throws unconditional exception"),
            Some("Consumes all gas"),
            Some("Used to mark invalid code paths")
        ),
    );

    // Keccak
    opcodes.insert(
        "SHA3".to_string(),
        opcode!(
            0x20,
            "SHA3",
            2,
            1,
            30,
            Fork::Frontier,
            None,
            "Compute Keccak-256 hash",
            Some("Inputs: offset, size | Output: keccak256(memory[offset:offset+size])"),
            Some("30 + 6 * (size + 31) / 32 + memory_expansion_cost"),
            Some("Despite the name, this is Keccak-256, not SHA3-256")
        ),
    );

    opcodes.insert(
        "KECCAK256".to_string(),
        opcode!(
            0x20,
            "KECCAK256",
            2,
            1,
            30,
            Fork::Frontier,
            None,
            "Compute Keccak-256 hash",
            Some("Inputs: offset, size | Output: keccak256(memory[offset:offset+size])"),
            Some("30 + 6 * (size + 31) / 32 + memory_expansion_cost"),
            Some("Alias for SHA3")
        ),
    );

    // Add aliases for PUSH without number
    opcodes.insert(
        "PUSH".to_string(),
        opcode!(
            0x60,
            "PUSH",
            0,
            1,
            3,
            Fork::Frontier,
            None,
            "Push item onto stack (variable size)",
            Some("Requires immediate value | Assembler determines size"),
            None,
            Some("Size is automatically determined based on the value")
        ),
    );

    opcodes
});

/// Check if an identifier is a valid opcode
pub fn is_opcode(name: &str) -> bool {
    OPCODES.contains_key(&name.to_uppercase())
}

/// Get opcode information
pub fn get_opcode_info(name: &str) -> Option<&'static OpcodeInfo> {
    OPCODES.get(&name.to_uppercase())
}

/// Check if an opcode is valid for a given fork
pub fn is_opcode_valid_in_fork(name: &str, fork: Fork) -> bool {
    if let Some(info) = get_opcode_info(name) {
        fork >= info.since && info.until.is_none_or(|until| fork < until)
    } else {
        false
    }
}

/// Global opcode by value table (reverse lookup)
pub static OPCODES_BY_VALUE: Lazy<HashMap<u8, &'static str>> = Lazy::new(|| {
    let mut by_value = HashMap::new();

    for (name, info) in OPCODES.iter() {
        // Skip aliases and only use the primary names
        if name == "SHA3" || name == "PUSH" {
            continue;
        }
        by_value.insert(info.opcode, info.name);
    }

    by_value
});

/// Get opcode name by its byte value
pub fn get_opcode_by_value(value: u8) -> Option<&'static str> {
    OPCODES_BY_VALUE.get(&value).copied()
}
