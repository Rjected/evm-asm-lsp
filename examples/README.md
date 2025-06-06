# EVM Assembly Examples

This directory contains example EVM Assembly files demonstrating various features of the language and the LSP.

## Files

### `example.eas`
A comprehensive example showing:
- Expression macros (constants)
- Constant evaluation with dependencies (`FEE = MAX_SUPPLY * 10 / 100`)
- Instruction macros with parameters
- Labels and jump targets
- Built-in functions (`.selector()`, `.keccak256()`)
- Documentation comments

### `test-evaluator.eas`
Tests for constant evaluation features:
- Basic arithmetic operations
- Hexadecimal values
- Bit shifting operations
- Complex nested expressions

### `test-hover.eas`
A copy of `example.eas` used for testing hover functionality.

## Usage

Open any of these files with the configured Neovim setup:
```bash
nvim -u config/nvim/init.lua examples/example.eas
```

Then try:
- Hovering over constants to see their computed values (press `K`)
- Jumping to label definitions (press `gd` on a label reference)
- Finding all references to a symbol (press `gr`)
- Getting code completion (start typing an opcode or directive)