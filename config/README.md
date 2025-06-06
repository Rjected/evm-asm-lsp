# Editor Configuration

This directory contains configuration files for various editors to use the EVM Assembly LSP with Tree-sitter support.

## Directory Structure

- `nvim/` - Neovim configurations
  - `init.lua` - Full-featured config with LSP and Tree-sitter
  - `minimal.lua` - Minimal LSP-only config
  - `debug.lua` - Config with debugging helpers
  
- `helix/` - Helix editor configuration
  - `languages.toml` - Language and grammar configuration

## Quick Start

### Neovim
```bash
# Use the provided configuration
nvim -u config/nvim/init.lua examples/example.eas

# Or copy to your config
cp config/nvim/init.lua ~/.config/nvim/init-evmasm.lua
```

### Helix
```bash
# Add to your config
cat config/helix/languages.toml >> ~/.config/helix/languages.toml

# Build the grammar
hx --grammar build
```

## Features Supported

- Syntax highlighting (Tree-sitter)
- Code completion (LSP)
- Hover information with computed constant values
- Go to definition
- Find references
- Code folding
- Smart indentation