# Test Files

This directory contains test scripts and utilities for the EVM Assembly LSP.

## Files

### `test-lsp-client.js`
A Node.js script that tests the LSP server by sending JSON-RPC messages. Useful for debugging LSP communication issues.

Usage:
```bash
node tests/test-lsp-client.js
```

### `test-constant-evaluation.rs`
Rust code for testing constant evaluation. This was moved to the proper test location in `crates/evm-asm-analysis/tests/`.

## Running Tests

For the full test suite:
```bash
cargo test
```

For specific component tests:
```bash
cargo test -p evm-asm-analysis   # Analysis and evaluation tests
cargo test -p evm-asm-parser     # Parser tests
cargo test -p evm-asm-lsp        # LSP server tests
```