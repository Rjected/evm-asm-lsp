# Scripts

## Setup Scripts

### `setup-nvim-treesitter.sh`
Sets up Neovim with Tree-sitter support for EVM Assembly. This script:
- Installs nvim-treesitter and nvim-lspconfig plugins
- Builds the LSP server
- Provides instructions for completing the setup

Usage:
```bash
./scripts/setup-nvim-treesitter.sh
```

### `fix-treesitter-queries.sh`
Creates symlinks for Tree-sitter queries if they're not being found. Only needed if you have issues with syntax highlighting.

### `quick-test-treesitter.sh`
Quick test script to verify Tree-sitter is working correctly. Creates a test file and provides step-by-step instructions.