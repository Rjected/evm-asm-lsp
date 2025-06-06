#!/bin/bash
# Quick test script for Tree-sitter highlighting

set -e

echo "Quick Tree-sitter test for EVM Assembly"
echo "======================================="
echo ""

# Check dependencies
if ! command -v nvim &> /dev/null; then
    echo "Error: Neovim not found!"
    exit 1
fi

if ! command -v npm &> /dev/null; then
    echo "Error: npm not found!"
    exit 1
fi

# Install nvim plugins if needed
NVIM_DATA="${XDG_DATA_HOME:-$HOME/.local/share}/nvim"
NVIM_PACK="$NVIM_DATA/site/pack/packer/start"

if [ ! -d "$NVIM_PACK/nvim-treesitter" ]; then
    echo "Installing nvim-treesitter..."
    git clone --depth 1 https://github.com/nvim-treesitter/nvim-treesitter "$NVIM_PACK/nvim-treesitter"
fi

# Fix queries path by creating symlink
TS_QUERIES="$NVIM_PACK/nvim-treesitter/queries/evm_asm"
if [ ! -e "$TS_QUERIES" ]; then
    echo "Creating queries symlink..."
    mkdir -p "$NVIM_PACK/nvim-treesitter/queries"
    ln -sf "$PWD/crates/tree-sitter-evm-asm/queries" "$TS_QUERIES"
fi

# Create a test file if it doesn't exist
if [ ! -f "test.eas" ]; then
    cat > test.eas << 'EOF'
; Test EVM Assembly file
#pragma target "cancun"

#define OWNER = 0x1234

main:
    caller
    push OWNER
    eq
    jumpi @authorized
    stop
    
authorized:
    jumpdest
    push .selector("transfer(address,uint256)")
    stop
EOF
fi

echo "Setup complete!"
echo ""
echo "Now run:"
echo "  nvim -u minimal-nvim-treesitter-debug.lua test.eas"
echo ""
echo "Inside nvim:"
echo "  1. Run :TSInstall evm_asm"
echo "  2. Run :wq to exit"
echo "  3. Open nvim again with the same command"
echo ""
echo "You should see syntax highlighting!"