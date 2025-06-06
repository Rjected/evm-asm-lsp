//! Simple test client for the EVM ASM LSP

use std::io::{self, Write};
use serde_json::{json, Value};

fn main() {
    // Create test EVM assembly content
    let test_content = r#"; Test EVM assembly
push 1
push 2
add
mstore  ; Store result
sstore  ; Save to storage
"#;

    println!("Test EVM Assembly Content:");
    println!("{}", test_content);
    println!("\n--- Testing Hover Information ---\n");

    // Test hovering over different opcodes
    test_hover("PUSH1", "Pushes 1 byte onto the stack");
    test_hover("ADD", "Addition operation");
    test_hover("MSTORE", "Memory store operation");
    test_hover("SSTORE", "Storage store operation");
}

fn test_hover(opcode: &str, description: &str) {
    // In a real test, this would communicate with the LSP
    // For now, we'll just demonstrate what the hover would show
    
    println!("Hovering over: {}", opcode);
    println!("Expected to see: {}", description);
    
    // Simulate getting opcode info
    if let Some(info) = get_sample_opcode_info(opcode) {
        println!("Hover content:\n{}\n", info);
    }
}

fn get_sample_opcode_info(opcode: &str) -> Option<String> {
    match opcode {
        "PUSH1" => Some(format!(
            "**PUSH1** (0x60)\n\n\
             Push 1 byte item onto stack\n\n\
             **Arguments:** Requires 1 byte immediate value after opcode\n\n\
             **Stack:** 0 → 1\n\
             **Gas:** 3 (base cost)\n\n\
             **Available since:** Frontier"
        )),
        "ADD" => Some(format!(
            "**ADD** (0x01)\n\n\
             Addition operation\n\n\
             **Arguments:** Inputs: a, b | Output: a + b\n\n\
             **Stack:** 2 → 1\n\
             **Gas:** 3 (base cost)\n\n\
             **Available since:** Frontier\n\n\
             **Note:** Result is mod 2^256"
        )),
        "MSTORE" => Some(format!(
            "**MSTORE** (0x52)\n\n\
             Save word to memory\n\n\
             **Arguments:** Inputs: offset, value\n\n\
             **Stack:** 2 → 0\n\
             **Gas:** 3 + memory_expansion_cost\n\n\
             **Available since:** Frontier\n\n\
             **Note:** Writes 32 bytes starting at offset"
        )),
        "SSTORE" => Some(format!(
            "**SSTORE** (0x55)\n\n\
             Save word to storage\n\n\
             **Arguments:** Inputs: key, value\n\n\
             **Stack:** 2 → 0\n\
             **Gas:** 20000 (set), 5000 (reset), 2900 (unchanged) + cold/warm costs\n\n\
             **Available since:** Frontier\n\n\
             **Note:** Gas refunds possible when clearing storage"
        )),
        _ => None,
    }
}