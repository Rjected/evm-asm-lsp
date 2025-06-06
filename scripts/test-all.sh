#!/bin/bash
# Run all tests locally - similar to what CI runs

set -e

echo "🔍 Running all tests..."
echo ""

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Function to run a command and check result
run_test() {
    local name=$1
    local cmd=$2
    
    echo -n "Running $name... "
    if eval "$cmd" > /dev/null 2>&1; then
        echo -e "${GREEN}✓${NC}"
        return 0
    else
        echo -e "${RED}✗${NC}"
        echo "  Command: $cmd"
        return 1
    fi
}

# Rust tests
echo "=== Rust Tests ==="
run_test "cargo check" "cargo check --all-features --workspace"
run_test "cargo test" "cargo test --all-features --workspace"
run_test "cargo fmt check" "cargo fmt --all -- --check"
run_test "cargo clippy" "cargo clippy --all-targets --all-features --workspace -- -D warnings"
run_test "cargo doc" "RUSTDOCFLAGS='-D warnings' cargo doc --no-deps --all-features --workspace"

# Tree-sitter tests (if in tree-sitter directory)
if [ -d "crates/tree-sitter-evm-asm" ]; then
    echo ""
    echo "=== Tree-sitter Tests ==="
    cd crates/tree-sitter-evm-asm
    
    if [ -f "package.json" ]; then
        run_test "npm install" "npm install"
        run_test "tree-sitter generate" "npm run generate"
        run_test "tree-sitter test" "npm test"
    else
        echo "  ⚠️  No package.json found, skipping npm tests"
    fi
    
    cd ../..
fi

# Build release binary
echo ""
echo "=== Release Build ==="
run_test "release build" "cargo build --release --bin evm-asm-lsp"

echo ""
echo "✅ All tests completed!"
echo ""
echo "To run individual test suites:"
echo "  cargo test -p evm-asm-analysis   # Analysis tests"
echo "  cargo test -p evm-asm-parser     # Parser tests"
echo "  cargo test -p evm-asm-lsp        # LSP tests"
echo ""
echo "To fix formatting issues:"
echo "  cargo fmt --all"