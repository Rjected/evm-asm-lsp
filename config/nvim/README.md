# Neovim Configuration for EVM Assembly LSP

This directory contains various Neovim configurations for using the EVM Assembly LSP with Tree-sitter support.

## Quick Start

Use the all-in-one configuration:
```bash
nvim -u config/nvim/init.lua some_file.eas
```

## Available Configurations

### `init.lua` (Recommended)
The main configuration with both LSP and Tree-sitter support. This is a copy of the all-in-one config and should be your starting point.

### `minimal.lua`
A minimal configuration without Tree-sitter, only LSP support.

### `debug.lua`
Configuration with debugging helpers for troubleshooting Tree-sitter issues.

## Installation

1. **Install dependencies**:
   ```bash
   ./scripts/setup-nvim-treesitter.sh
   ```

2. **Use the configuration**:
   ```bash
   nvim -u config/nvim/init.lua example.eas
   ```

3. **Install the Tree-sitter parser** (first time only):
   ```vim
   :TSInstall evm_asm
   ```

## Key Bindings

- `K` - Show hover information
- `gd` - Go to definition
- `gr` - Find references
- `<space>rn` - Rename symbol
- `<space>ca` - Code actions
- `za` - Toggle fold
- `<F1>` - Show help

## Integrating with Your Config

To add EVM Assembly support to your existing Neovim configuration, add the following to your `init.lua`:

```lua
-- Register the parser
local parser_config = require "nvim-treesitter.parsers".get_parser_configs()
parser_config.evm_asm = {
  install_info = {
    url = vim.fn.expand("~/projects/evm-asm-lsp/crates/tree-sitter-evm-asm"),
    files = {"src/parser.c"},
    generate_requires_npm = false,
    requires_generate_from_grammar = false,
  },
  filetype = "evmasm",
}

-- Set up filetype detection
vim.filetype.add({
  extension = {
    eas = 'evmasm',
    evm = 'evmasm',
    evmasm = 'evmasm',
  }
})

-- Configure LSP
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

configs.evm_asm_lsp = {
  default_config = {
    cmd = { 'evm-asm-lsp' }, -- or full path
    filetypes = { 'evmasm' },
    root_dir = lspconfig.util.root_pattern('.git', 'Cargo.toml') or vim.fn.getcwd,
  },
}

lspconfig.evm_asm_lsp.setup({})
```