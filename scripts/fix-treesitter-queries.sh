#!/bin/bash
# Fix Tree-sitter queries by creating symlinks in the correct location

set -e

echo "Fixing Tree-sitter query paths..."

# Get the tree-sitter parser installation directory
TS_PARSERS_DIR="$HOME/.local/share/nvim/site/pack/packer/start/nvim-treesitter/queries"

# Create queries directory if it doesn't exist
mkdir -p "$TS_PARSERS_DIR"

# Create symlink for evm_asm queries
if [ ! -e "$TS_PARSERS_DIR/evm_asm" ]; then
    echo "Creating symlink for evm_asm queries..."
    ln -s "$HOME/projects/evm-asm-lsp/crates/tree-sitter-evm-asm/queries" "$TS_PARSERS_DIR/evm_asm"
    echo "✓ Symlink created"
else
    echo "✓ evm_asm queries already linked"
fi

echo ""
echo "Queries should now be available to Tree-sitter!"
echo "Try opening nvim again with: nvim -u minimal-nvim-treesitter-manual.lua example.eas"