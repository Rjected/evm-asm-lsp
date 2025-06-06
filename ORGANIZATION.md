# Project Organization

This document describes the organization of the EVM Assembly LSP project after cleanup and restructuring.

## Directory Structure

```
evm-asm-lsp/
├── config/                  # Editor configurations
│   ├── nvim/               # Neovim configs with Tree-sitter support
│   │   ├── init.lua        # Full-featured config (recommended)
│   │   ├── minimal.lua     # LSP-only config
│   │   ├── debug.lua       # Config with debugging helpers
│   │   └── README.md       # Neovim setup instructions
│   ├── helix/              # Helix editor config
│   │   └── languages.toml  # Language and grammar config
│   └── README.md           # General config instructions
│
├── crates/                  # Rust workspace crates
│   ├── evm-asm-ast/        # AST definitions
│   ├── evm-asm-lexer/      # Tokenizer
│   ├── evm-asm-parser/     # Parser
│   ├── evm-asm-evm/        # EVM opcode definitions
│   ├── evm-asm-analysis/   # Analysis and constant evaluation
│   ├── evm-asm-lsp/        # LSP implementation
│   ├── evm-asm-lsp-server/ # LSP binary
│   └── tree-sitter-evm-asm/# Tree-sitter grammar
│
├── examples/                # Example EVM Assembly files
│   ├── example.eas         # Comprehensive example
│   ├── example.evmasm      # Alternative syntax example
│   ├── test-evaluator.eas  # Constant evaluation tests
│   ├── demo_*.eas          # Various feature demos
│   └── README.md           # Example descriptions
│
├── scripts/                 # Setup and utility scripts
│   ├── setup-nvim-treesitter.sh    # Neovim setup
│   ├── fix-treesitter-queries.sh   # Query path fixes
│   ├── quick-test-treesitter.sh    # Quick test
│   └── README.md                   # Script descriptions
│
├── tests/                   # Test files
│   ├── test-lsp-client.js  # LSP client test
│   └── README.md           # Test instructions
│
├── vscode-extension/        # VS Code extension
├── README.md               # Main documentation
├── QUICKSTART.md          # Quick start guide
└── Cargo.toml             # Workspace configuration
```

## Key Changes Made

1. **Consolidated configurations**: All editor configs moved to `config/` directory
2. **Organized examples**: All example files moved to `examples/` directory  
3. **Cleaned up scripts**: Setup scripts moved to `scripts/` directory
4. **Updated documentation**: Added Tree-sitter setup instructions to README
5. **Removed duplicates**: Eliminated redundant config files

## Using the Organized Structure

### For Users
- Start with `README.md` for overview
- Use `config/nvim/init.lua` for Neovim setup
- Check `examples/` for code samples

### For Developers
- Crates are in `crates/` following Rust workspace conventions
- Tests are with their respective crates
- Integration tests in `tests/`

### For Contributors
- Follow the workspace structure
- Add examples to `examples/`
- Update relevant README files when adding features