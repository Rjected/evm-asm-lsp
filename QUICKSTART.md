# Quick Start Guide for EVM ASM LSP

## Installation

1. Build the LSP server:
   ```bash
   cargo build --release
   ```

2. The binary will be at `target/release/evm-asm-lsp`

## Editor Setup

### VS Code

1. Install the extension from the `vscode-extension` directory:
   ```bash
   cd vscode-extension
   npm install
   npm run compile
   ```

2. Link the extension for development:
   ```bash
   ln -s $PWD ~/.vscode/extensions/evm-asm-lsp
   ```

3. Restart VS Code and open a `.eas` file

### Neovim

1. Install the LSP binary to your PATH:
   ```bash
   cargo install --path .
   ```

2. Add the configuration from `nvim-config.lua` to your Neovim config

3. Open a `.eas` file and test:
   - Hover: Place cursor on an opcode and press `K`
   - Completion: Type part of an opcode and press `Ctrl+X Ctrl+O`
   - Diagnostics: Errors will appear automatically

### Helix

1. Add the configuration from `helix-languages.toml` to `~/.config/helix/languages.toml`

2. Ensure `evm-asm-lsp` is in your PATH

3. Open a `.eas` file

## Testing Without an Editor

### Method 1: Simple Test
```bash
# Run the example test
cargo run --example test_client
```

### Method 2: Integration Tests
```bash
cargo test
```

### Method 3: Manual Protocol Test
```bash
./test-manual.sh
# Then paste the example messages shown
```

## Features to Try

1. **Hover Information**: Hover over any opcode to see:
   - Description
   - Arguments and their meanings
   - Stack effects
   - Gas calculation formula
   - Fork availability
   - Important notes

2. **Auto-completion**: Start typing an opcode to see suggestions with documentation

3. **Diagnostics**: The LSP will show errors for:
   - Invalid opcodes for the target fork
   - Jumps to dotted labels
   - Undefined label references
   - Wrong number of macro arguments

4. **Document Symbols**: Navigate through labels and macros in your file

## Example File

Create `test.eas`:

```asm
; EVM Assembly Example
#pragma target "shanghai"

#define SLOT_OWNER = 0

; Check caller is owner
main:
    caller
    push SLOT_OWNER
    sload
    eq
    jumpi @authorized
    
    ; Not authorized
    push 0
    push 0
    revert
    
authorized:
    ; Your code here
    stop
```

Open this file in your configured editor to test all features!