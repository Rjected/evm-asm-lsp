# EVM Assembly Language Server & Tools

[![CI](https://github.com/rjected/evm-asm-lsp/workflows/CI/badge.svg)](https://github.com/rjected/evm-asm-lsp/actions/workflows/ci.yml)
[![Security Audit](https://github.com/rjected/evm-asm-lsp/workflows/Security%20Audit/badge.svg)](https://github.com/rjected/evm-asm-lsp/actions/workflows/security.yml)
[![Tree-sitter](https://github.com/rjected/evm-asm-lsp/workflows/Tree-sitter%20CI/badge.svg)](https://github.com/rjected/evm-asm-lsp/actions/workflows/tree-sitter.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![License: Apache 2.0](https://img.shields.io/badge/License-Apache%202.0-blue.svg)](https://opensource.org/licenses/Apache-2.0)

A comprehensive Language Server Protocol (LSP) implementation and toolchain for EVM Assembly using the [geas](https://github.com/fjl/geas) syntax.

## 🚀 Quick Start

```bash
# Install the LSP server and CLI tools
cargo install --path crates/evm-asm-lsp-server
cargo install --path crates/evm-asm-cli

# For Neovim users (with Tree-sitter support)
./scripts/setup-nvim-treesitter.sh
nvim -u config/nvim/init.lua examples/example.eas

# Test the assembler
evmasm assemble examples/example.eas --print-labels

# Disassemble bytecode
evmasm disassemble 0x600160020100 --pc
```

## ✨ Features

### Language Server
- **🔍 Real-time Diagnostics**: Syntax errors, invalid opcodes, undefined labels
- **💡 Intelligent Hover**: Opcode details, gas costs, stack effects, fork requirements
- **🔤 Auto-completion**: Opcodes, directives, builtin functions with documentation
- **🏷️ Symbol Navigation**: Go-to definition and find references for labels/macros
- **📊 Semantic Analysis**: Validates opcodes against target EVM fork
- **🧮 Constant Evaluation**: Automatically computes expression macro values
- **🎨 Tree-sitter Integration**: Syntax highlighting, code folding, smart indentation
- **📁 Document Symbols**: Navigate through labels, macros, and sections

### Assembler & Disassembler
- **🔧 Full geas Compatibility**: Supports all geas syntax features
- **📦 Include Support**: `#include` for source files, `#assemble` for bytecode embedding
- **🏗️ Macro System**: Both expression macros (`#define FOO = 42`) and instruction macros
- **🎯 Label Resolution**: Automatic address calculation with jump optimization
- **🔄 Round-trip Support**: Assemble → Disassemble → Assemble preserves functionality
- **🛠️ Multiple Output Formats**: Binary, hex, or hex-prefixed output

## 📂 Project Structure

```
evm-asm-lsp/
├── crates/                    # Rust workspace
│   ├── evm-asm-ast/          # AST definitions
│   ├── evm-asm-lexer/        # Tokenization (logos)
│   ├── evm-asm-parser/       # Recursive descent parser
│   ├── evm-asm-evm/          # EVM opcode definitions
│   ├── evm-asm-analysis/     # Semantic analysis & evaluation
│   ├── evm-asm-assembler/    # Assembler implementation
│   ├── evm-asm-disassembler/ # Disassembler implementation
│   ├── evm-asm-cli/          # CLI tools (evmasm)
│   ├── evm-asm-lsp/          # LSP implementation
│   ├── evm-asm-lsp-server/   # LSP binary
│   └── tree-sitter-evm-asm/  # Tree-sitter grammar
├── config/                    # Editor configurations
├── examples/                  # Example files
├── scripts/                   # Setup utilities
└── vscode-extension/          # VS Code extension
```

## 🛠️ Installation

### From Source
```bash
# Clone the repository
git clone https://github.com/rjected/evm-asm-lsp
cd evm-asm-lsp

# Install all tools
cargo install --path crates/evm-asm-lsp-server  # LSP server
cargo install --path crates/evm-asm-cli         # CLI assembler/disassembler
```

### System Requirements
- Rust 1.70.0 or later
- For Tree-sitter support: Node.js (optional)

## 📝 Editor Setup

### Neovim

#### With Tree-sitter (Recommended)
```bash
# Quick setup
./scripts/setup-nvim-treesitter.sh
nvim -u config/nvim/init.lua examples/example.eas

# First time: Install the parser
:TSInstall evm_asm
```

#### Manual Configuration
Add to your Neovim config:
```lua
-- Register Tree-sitter parser
local parser_config = require "nvim-treesitter.parsers".get_parser_configs()
parser_config.evm_asm = {
  install_info = {
    url = "~/path/to/evm-asm-lsp/crates/tree-sitter-evm-asm",
    files = {"src/parser.c"},
  },
  filetype = "evmasm",
}

-- Configure LSP
require('lspconfig.configs').evm_asm_lsp = {
  default_config = {
    cmd = { 'evm-asm-lsp' },
    filetypes = { 'evmasm' },
    root_dir = require('lspconfig.util').root_pattern('.git'),
  },
}
require('lspconfig').evm_asm_lsp.setup({})
```

### VS Code
```bash
cd vscode-extension
npm install
npm run compile
# Link for development
ln -s $PWD ~/.vscode/extensions/evm-asm-lsp
```

### Helix
```bash
# Add to ~/.config/helix/languages.toml
cat config/helix/languages.toml >> ~/.config/helix/languages.toml
hx --grammar build
```

## 🔧 CLI Usage

### Assembler
```bash
# Basic assembly
evmasm assemble input.eas

# With options
evmasm assemble input.eas \
  --output bytecode.hex \
  --format hex-prefixed \
  --print-labels \
  --target shanghai

# Include paths for #include directives
evmasm assemble main.eas -I ./lib -I ./includes
```

### Disassembler
```bash
# From hex string
evmasm disassemble 0x600160020100

# From file
evmasm disassemble bytecode.hex --pc --blocks

# With formatting options
evmasm disassemble bytecode.bin \
  --binary \
  --uppercase \
  --pc \
  --output disasm.eas
```

## 📖 Supported Syntax

### Instructions
All EVM opcodes from Frontier through Prague, including:
- Stack operations: `PUSH`, `POP`, `DUP`, `SWAP`
- Arithmetic: `ADD`, `MUL`, `DIV`, `MOD`, `EXP`
- Comparison: `LT`, `GT`, `EQ`, `ISZERO`
- Bitwise: `AND`, `OR`, `XOR`, `NOT`, `SHL`, `SHR`
- Memory/Storage: `MLOAD`, `MSTORE`, `SLOAD`, `SSTORE`, `TLOAD`, `TSTORE`, `MCOPY`
- Control flow: `JUMP`, `JUMPI`, `JUMPDEST`
- Environmental: `CALLER`, `CALLVALUE`, `CALLDATALOAD`, `BASEFEE`, `BLOBHASH`, `BLOBBASEFEE`
- Contract interaction: `CREATE`, `CREATE2`, `CALL`, `DELEGATECALL`, `STATICCALL`

### Directives
```asm
#pragma target "shanghai"      ; Set target EVM version
#include "utils.eas"          ; Include source file
#assemble "runtime.eas"       ; Assemble and embed bytecode
```

### Macros
```asm
; Expression macros (constants)
#define OWNER_SLOT = 0
#define FEE = 100
#define MAX_FEE = FEE * 10

; Instruction macros (code templates)
#define %require_owner {
    caller
    push OWNER_SLOT
    sload
    eq
    jumpi @ok
    push 0
    push 0
    revert
  ok:
}

; Parameterized macros
#define %add_const(x) {
    push $x
    add
}
```

### Labels
```asm
main:           ; Regular label (emits JUMPDEST)
    push @end   ; Reference to label
    jump

.loop:          ; Dotted label (no JUMPDEST)
    ; Used for internal macro labels
    
end:
    stop
```

### Builtin Functions
```asm
push .selector("transfer(address,uint256)")  ; 4-byte selector
push .keccak256("hello")                     ; Keccak hash
push .topic("Transfer(address,address,uint256)")  ; Event topic
```

## 🧪 Example

```asm
; ERC20 Transfer Function
#pragma target "shanghai"

#define SELECTOR_TRANSFER = 0xa9059cbb
#define %require(condition) {
    $condition
    jumpi @ok
    push 0
    push 0
    revert
  ok:
}

main:
    ; Check selector
    push 0
    calldataload
    push 0xe0
    shr
    push SELECTOR_TRANSFER
    eq
    %require()
    
    ; Load arguments
    push 4
    calldataload    ; recipient
    push 36
    calldataload    ; amount
    
    ; Transfer logic here...
    
    ; Return success
    push 1
    push 0
    mstore
    push 32
    push 0
    return
```

## 🔬 Development

### Building
```bash
# Debug build
cargo build

# Release build
cargo build --release

# Run tests
cargo test --workspace

# Run specific test
cargo test -p evm-asm-parser test_parse_labels
```

### Architecture
The project uses a standard compiler architecture:
1. **Lexer** → Tokens
2. **Parser** → AST
3. **Analysis** → Symbol table & validation
4. **Assembler** → Bytecode generation
5. **LSP** → Editor integration

Each component is a separate crate for modularity and reusability.

## 🤝 Contributing

Contributions are welcome! Please:
1. Fork the repository
2. Create a feature branch
3. Write tests for new functionality
4. Submit a pull request

## 📄 License

This project is dual-licensed under MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE) for details.

## 🙏 Acknowledgments

- [geas](https://github.com/fjl/geas) - Reference implementation and syntax
- [Tower LSP](https://github.com/ebkalderon/tower-lsp) - LSP framework
- [Tree-sitter](https://tree-sitter.github.io/) - Parsing and syntax highlighting