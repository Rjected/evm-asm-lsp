# evm-asm-lsp

[![CI](https://github.com/rjected/evm-asm-lsp/workflows/CI/badge.svg)](https://github.com/rjected/evm-asm-lsp/actions/workflows/ci.yml)
[![Security Audit](https://github.com/rjected/evm-asm-lsp/workflows/Security%20Audit/badge.svg)](https://github.com/rjected/evm-asm-lsp/actions/workflows/security.yml)
[![Tree-sitter](https://github.com/rjected/evm-asm-lsp/workflows/Tree-sitter%20Tests/badge.svg)](https://github.com/rjected/evm-asm-lsp/actions/workflows/tree-sitter.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)

Language Server Protocol implementation and assembler toolkit for EVM bytecode. Supports the [geas](https://github.com/fjl/geas) syntax for low-level EVM programming.

## Quick Start

```bash
# Install
cargo install --path crates/lsp-server
cargo install --path crates/cli

# Assemble
evmasm assemble examples/example.eas

# Disassemble  
evmasm disassemble 0x600160020100 --pc
```

## Features

### Language Server
- Real-time diagnostics for syntax errors and invalid opcodes
- Hover documentation with gas costs and stack effects
- Go-to-definition and find-references for labels and macros
- Auto-completion for opcodes, macros, and builtin functions
- Fork-aware validation (shanghai, cancun, prague)
- Stack comment validation - validates `; [item1, item2]` comments against actual stack state
- Builtin function evaluation in hover (shows computed values for .selector, .keccak256, etc.)

### Assembler
- Full geas compatibility including macros and includes
- Expression evaluation and constant folding
- Automatic jump label resolution
- Multiple output formats (hex, binary, hex-prefixed)

### Tree-sitter Grammar
- Syntax highlighting for Neovim, Helix, and other Tree-sitter enabled editors
- Semantic indentation and code folding
- TextMate grammar for VS Code

## Installation

### Requirements
- Rust 1.70.0 or later
- Node.js (optional, for Tree-sitter)

### From Source
```bash
git clone https://github.com/rjected/evm-asm-lsp
cd evm-asm-lsp

# Install LSP server
cargo install --path crates/lsp-server

# Install CLI tools
cargo install --path crates/cli
```

## Editor Setup

### Neovim

Add to your config:
```lua
-- LSP setup
local lspconfig = require('lspconfig')
require('lspconfig.configs').evm_asm_lsp = {
  default_config = {
    cmd = { 'evm-asm-lsp' },
    filetypes = { 'evmasm', 'eas' },
    root_dir = lspconfig.util.root_pattern('.git'),
  },
}
lspconfig.evm_asm_lsp.setup({})

-- Tree-sitter setup (for syntax highlighting)
local parser_config = require('nvim-treesitter.parsers').get_parser_configs()
parser_config.evm_asm = {
  install_info = {
    url = '~/path/to/evm-asm-lsp/crates/tree-sitter-evm-asm',
    files = {'src/parser.c'},
  },
  filetype = 'evmasm',
}
```

Then install the parser:
```vim
:TSInstall evm_asm
```

### VS Code

```bash
cd vscode-extension
npm install
npm run compile
ln -s $PWD ~/.vscode/extensions/evm-asm-lsp
```

### Helix

```bash
cat config/helix/languages.toml >> ~/.config/helix/languages.toml
hx --grammar build
```

## Language Reference

### Basic Syntax

```asm
; Comments start with semicolon
#pragma target "shanghai"      ; Set target EVM version

; Labels
main:                         ; Creates a JUMPDEST
    push @main               ; Push label address
    jump

; Macros
#define SLOT_OWNER = 0x00    ; Constants
#define TRANSFER_SELECTOR = 0xa9059cbb

#define %safe_add {          ; Instruction macro
    dup2 add                 ; $1 + $2
    dup1 swap2 gt           ; check overflow
    jumpi @panic
}

; Builtin functions
push .selector("transfer(address,uint256)")
push .keccak256("Transfer(address,address,uint256)")

; Stack comments for validation
push1 0x01          ; [0x01]
push1 0x02          ; [0x01, 0x02]
add                 ; [sum]
dup1                ; [sum, sum]
```

### CLI Usage

```bash
# Assemble with options
evmasm assemble input.eas \
  --output bytecode.hex \
  --format hex-prefixed \
  --print-labels \
  --target shanghai

# Include paths
evmasm assemble main.eas -I ./lib -I ./includes

# Disassemble with program counter
evmasm disassemble bytecode.hex --pc --uppercase
```

## Architecture

The project follows a traditional compiler architecture:

```
Source → Lexer → Parser → Analysis → Assembler → Bytecode
                    ↓
                   LSP
```

Key components:
- `lexer` - Tokenization using logos
- `parser` - Recursive descent parser producing AST
- `analysis` - Symbol resolution and validation  
- `assembler` - Bytecode generation with label resolution
- `lsp` - Language server implementation
- `tree-sitter-evm-asm` - Incremental parsing for editors

## Development

```bash
# Build everything
cargo build --workspace

# Run tests
cargo test --workspace

# Check code
cargo clippy --workspace --lib --examples --tests

# Run specific component tests
cargo test -p parser
cargo test -p assembler test_labels
```

## Acknowledgments

- [geas](https://github.com/fjl/geas) by Felix Lange - Reference implementation and syntax design
- [Tower LSP](https://github.com/ebkalderon/tower-lsp) - Async LSP framework
- [Tree-sitter](https://tree-sitter.github.io/) - Incremental parsing library

## License

Dual-licensed under MIT OR Apache-2.0