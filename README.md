# EVM ASM Language Server

[![CI](https://github.com/dan/evm-asm-lsp/workflows/CI/badge.svg)](https://github.com/dan/evm-asm-lsp/actions/workflows/ci.yml)
[![Security Audit](https://github.com/dan/evm-asm-lsp/workflows/Security%20Audit/badge.svg)](https://github.com/dan/evm-asm-lsp/actions/workflows/security.yml)

A Language Server Protocol (LSP) implementation for EVM Assembly using the [geas](https://github.com/fjl/geas) syntax.

## Features

- **Syntax Checking**: Real-time parsing and error reporting
- **Hover Information**: Shows opcode details, gas costs, and stack effects
- **Auto-completion**: Complete opcodes, directives, and builtin functions
- **Document Symbols**: Navigate labels and macro definitions
- **Go-to Definition**: Jump to label and macro definitions (including within macros!)
- **Find References**: Find all usages of labels and macros
- **Semantic Analysis**: Validates opcodes against target EVM fork
- **Constant Evaluation**: Automatically computes values of expression macros (e.g., `FEE = MAX_SUPPLY * 10 / 100`)
- **Tree-sitter Support**: Syntax highlighting, code folding, and smart indentation
- **Folding**: Collapse macro definitions

### Enhanced Macro Support

The LSP provides comprehensive support for macros:
- **Label Scoping**: Labels within macros are properly scoped
- **Hover**: Hovering over `@ok` in `jumpi @ok` shows information about the label, even when it's defined within a macro
- **Go-to Definition**: Ctrl+Click on `@ok` jumps to the `ok:` label definition within the same macro
- **Find References**: Find all usages of labels, including those within macro contexts
- **Constant Evaluation**: Expression macros show computed values on hover (e.g., `FEE = 100000 (0x186a0)`)

## Project Structure

This project is organized as a Cargo workspace with the following crates:

- `crates/evm-asm-ast`: Abstract syntax tree definitions
- `crates/evm-asm-lexer`: Tokenization using logos
- `crates/evm-asm-parser`: Recursive descent parser
- `crates/evm-asm-evm`: EVM opcode definitions and validation
- `crates/evm-asm-analysis`: Semantic analysis, symbol resolution, and constant evaluation
- `crates/evm-asm-lsp`: LSP server implementation
- `crates/evm-asm-lsp-server`: Binary executable for the LSP
- `crates/tree-sitter-evm-asm`: Tree-sitter grammar for syntax highlighting

Additional directories:
- `config/`: Editor configuration files (Neovim, Helix)
- `examples/`: Example EVM Assembly files
- `scripts/`: Setup and utility scripts
- `tests/`: Test files and scripts

## Installation

```bash
cargo install --path crates/evm-asm-lsp-server
```

## Usage

The language server communicates via stdin/stdout using the Language Server Protocol. It's designed to be used with LSP-compatible editors like VS Code, Neovim, or Emacs.

### Running the server

```bash
evm-asm-lsp
```

### Editor Integration

#### Neovim (with Tree-sitter)

1. **Quick setup**:
   ```bash
   ./scripts/setup-nvim-treesitter.sh
   nvim -u config/nvim/init.lua examples/example.eas
   ```

2. **Install the parser** (first time only):
   ```vim
   :TSInstall evm_asm
   ```

3. **Add to your config** (for permanent setup):
   ```lua
   -- Register the parser
   local parser_config = require "nvim-treesitter.parsers".get_parser_configs()
   parser_config.evm_asm = {
     install_info = {
       url = "~/projects/evm-asm-lsp/crates/tree-sitter-evm-asm",
       files = {"src/parser.c"},
       generate_requires_npm = false,
       requires_generate_from_grammar = false,
     },
     filetype = "evmasm",
   }

   -- Configure LSP
   require('lspconfig.configs').evm_asm_lsp = {
     default_config = {
       cmd = { 'evm-asm-lsp' },
       filetypes = { 'evmasm' },
       root_dir = require('lspconfig.util').root_pattern('.git', 'Cargo.toml'),
     },
   }
   require('lspconfig').evm_asm_lsp.setup({})
   ```

See `config/nvim/README.md` for more detailed configuration options.

#### VS Code
A VS Code extension is available in the `vscode-extension/` directory.

#### Helix
Add the configuration from `config/helix/languages.toml` to your Helix config:
```bash
cat config/helix/languages.toml >> ~/.config/helix/languages.toml
hx --grammar build
```

## Supported Syntax

The language server supports the full geas syntax including:

- EVM opcodes (PUSH, ADD, JUMP, etc.)
- Labels and dotted labels
- Expression macros: `#define FOO = 42`
- Instruction macros: `#define %macro { ... }`
- Directives: `#include`, `#assemble`, `#pragma`
- Builtin functions: `.selector()`, `.keccak256()`, etc.
- Comments starting with `;`

## Development

### Building

```bash
cargo build --release
```

### Running Tests

```bash
cargo test --workspace
```

## License

This project is licensed under MIT OR Apache-2.0.