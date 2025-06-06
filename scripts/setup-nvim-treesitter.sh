#!/bin/bash
# Setup script for nvim with tree-sitter support for EVM Assembly

set -e

echo "Setting up nvim with Tree-sitter support for EVM Assembly..."

# Check if nvim is installed
if ! command -v nvim &> /dev/null; then
    echo "Error: Neovim not found. Please install nvim first."
    exit 1
fi

# Create nvim data directory if it doesn't exist
NVIM_DATA="${XDG_DATA_HOME:-$HOME/.local/share}/nvim"
NVIM_PACK="$NVIM_DATA/site/pack/packer/start"
mkdir -p "$NVIM_PACK"

# Install nvim-treesitter if not present
if [ ! -d "$NVIM_PACK/nvim-treesitter" ]; then
    echo "Installing nvim-treesitter..."
    git clone https://github.com/nvim-treesitter/nvim-treesitter "$NVIM_PACK/nvim-treesitter"
else
    echo "nvim-treesitter already installed"
fi

# Install nvim-lspconfig if not present
if [ ! -d "$NVIM_PACK/nvim-lspconfig" ]; then
    echo "Installing nvim-lspconfig..."
    git clone https://github.com/neovim/nvim-lspconfig "$NVIM_PACK/nvim-lspconfig"
else
    echo "nvim-lspconfig already installed"
fi

# Build the LSP server
echo "Building EVM ASM LSP server..."
cd "$(dirname "$0")"
cargo build --release

echo ""
echo "Setup complete! To use:"
echo ""
echo "1. Test with minimal config:"
echo "   nvim -u minimal-nvim-treesitter-manual.lua example.eas"
echo ""
echo "2. Inside nvim, run:"
echo "   :TSInstall evm_asm"
echo ""
echo "3. Restart nvim and open any .eas file"
echo ""
echo "Key bindings:"
echo "  K  - hover"
echo "  gd - goto definition"
echo "  gr - find references"
echo "  za - toggle fold"