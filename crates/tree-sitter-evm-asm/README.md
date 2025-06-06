# tree-sitter-evm-asm

A [Tree-sitter](https://tree-sitter.github.io/tree-sitter/) grammar for EVM Assembly (geas syntax).

## Features

- Full support for EVM assembly syntax
- Syntax highlighting
- Code folding
- Indentation
- Local variable tracking

## Quick Setup for Neovim

### Option 1: Using the provided setup script (Recommended)

From the project root:
```bash
./setup-nvim-treesitter.sh
nvim -u minimal-nvim-treesitter-manual.lua example.eas
# Inside nvim: :TSInstall evm_asm
```

### Option 2: Manual setup

1. Install required plugins:
```bash
# Install nvim-treesitter
git clone https://github.com/nvim-treesitter/nvim-treesitter \
  ~/.local/share/nvim/site/pack/packer/start/nvim-treesitter

# Install nvim-lspconfig (for LSP support)
git clone https://github.com/neovim/nvim-lspconfig \
  ~/.local/share/nvim/site/pack/packer/start/nvim-lspconfig
```

2. Add to your nvim config:
```lua
-- Add the parser configuration
local parser_config = require "nvim-treesitter.parsers".get_parser_configs()
parser_config.evm_asm = {
  install_info = {
    url = vim.fn.expand("~/projects/evm-asm-lsp/crates/tree-sitter-evm-asm"),
    files = {"src/parser.c"},
    branch = "main",
    generate_requires_npm = false,
    requires_generate_from_grammar = false,
  },
  filetype = "evmasm",
}

-- Configure highlighting
require'nvim-treesitter.configs'.setup {
  highlight = {
    enable = true,
  },
  indent = {
    enable = true,
  },
}

-- Set filetype for .eas files
vim.api.nvim_create_autocmd({"BufRead", "BufNewFile"}, {
  pattern = {"*.eas", "*.evm", "*.evmasm"},
  command = "set filetype=evmasm",
})
```

3. Install the parser:
```vim
:TSInstall evm_asm
```

## Using with Other Editors

### Helix

Add to `~/.config/helix/languages.toml`:
```toml
[[language]]
name = "evmasm"
scope = "source.evmasm"
injection-regex = "evmasm"
file-types = ["eas", "evm", "evmasm"]
comment-token = ";"
indent = { tab-width = 4, unit = "    " }

[[grammar]]
name = "evmasm"
source = { path = "~/projects/evm-asm-lsp/crates/tree-sitter-evm-asm" }
```

Then run:
```bash
hx --grammar build
```

## Building from Source

```bash
npm install
npm run generate
npm test
```

## Syntax Support

- **Instructions**: All EVM opcodes including latest EIPs
- **Labels**: Regular (label:) and dotted (.label:) labels
- **Macros**: 
  - Expression macros: `#define CONSTANT = 0x42`
  - Instruction macros: `#define %macro_name { ... }`
  - Parameterized macros: `#define %add(a, b) { push $a push $b add }`
- **Directives**: `#pragma`, `#include`, `#assemble`, `#define`
- **Built-in functions**: `.selector()`, `.keccak256()`, etc.
- **Comments**: Line comments starting with `;`
- **Expressions**: Binary operations, function calls, identifiers, label references (@label)

## Example

```asm
; EVM Assembly example
#pragma target "cancun"

#define OWNER_SLOT = 0x00

#define %require_owner {
    caller
    push OWNER_SLOT
    sload
    eq
    jumpi @authorized
    push 0
    push 0
    revert
  authorized:
    jumpdest
}

main:
    %require_owner
    push .selector("transfer(address,uint256)")
    stop
```