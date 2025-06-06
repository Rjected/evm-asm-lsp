//! Assembly context for tracking state during assembly

use std::collections::HashMap;
use std::path::PathBuf;

use evm_asm_analysis::SymbolTable;
use evm_asm_ast::MacroDefinition;
use evm_asm_evm::Fork;

/// Assembly context holds all state during assembly
pub struct AssemblyContext {
    /// Symbol table from analysis phase
    pub symbols: SymbolTable,

    /// Current target fork
    pub target_fork: Fork,

    /// Macro definitions (both expression and instruction macros)
    pub macros: HashMap<String, MacroDefinition>,

    /// Label addresses (filled during label resolution)
    pub label_addresses: HashMap<String, usize>,

    /// Current macro expansion depth (to detect circular expansion)
    pub macro_depth: usize,

    /// Maximum allowed macro expansion depth
    pub max_macro_depth: usize,

    /// Include paths for resolving includes
    pub include_paths: Vec<PathBuf>,

    /// Current file being assembled (for relative includes)
    pub current_file: Option<PathBuf>,

    /// Collected bytecode
    pub bytecode: Vec<u8>,

    /// Current bytecode position
    pub current_position: usize,
}

impl AssemblyContext {
    /// Create a new assembly context
    pub fn new() -> Self {
        Self {
            symbols: SymbolTable::new(),
            target_fork: Fork::Shanghai, // Default to Shanghai
            macros: HashMap::new(),
            label_addresses: HashMap::new(),
            macro_depth: 0,
            max_macro_depth: 100,
            include_paths: vec![],
            current_file: None,
            bytecode: Vec::new(),
            current_position: 0,
        }
    }

    /// Set the target fork
    pub fn set_target_fork(&mut self, fork: Fork) {
        self.target_fork = fork;
    }

    /// Add an include path
    pub fn add_include_path(&mut self, path: PathBuf) {
        self.include_paths.push(path);
    }

    /// Register a macro definition
    pub fn register_macro(&mut self, macro_def: MacroDefinition) {
        let name = match &macro_def {
            MacroDefinition::Expression { name, .. } => name.clone(),
            MacroDefinition::Instruction { name, .. } => name.clone(),
        };
        self.macros.insert(name, macro_def);
    }

    /// Get a macro definition
    pub fn get_macro(&self, name: &str) -> Option<&MacroDefinition> {
        self.macros.get(name)
    }

    /// Set a label address
    pub fn set_label_address(&mut self, label: String, address: usize) {
        self.label_addresses.insert(label, address);
    }

    /// Get a label address
    pub fn get_label_address(&self, label: &str) -> Option<usize> {
        self.label_addresses.get(label).copied()
    }

    /// Append bytecode
    pub fn emit(&mut self, bytes: &[u8]) {
        self.bytecode.extend_from_slice(bytes);
        self.current_position += bytes.len();
    }

    /// Get the current bytecode position
    pub fn position(&self) -> usize {
        self.current_position
    }

    /// Resolve an include file path
    pub fn resolve_include(&self, path: &str) -> Option<PathBuf> {
        // First try relative to current file
        if let Some(current) = &self.current_file {
            if let Some(parent) = current.parent() {
                let candidate = parent.join(path);
                if candidate.exists() {
                    return Some(candidate);
                }
            }
        }

        // Then try include paths
        for include_path in &self.include_paths {
            let candidate = include_path.join(path);
            if candidate.exists() {
                return Some(candidate);
            }
        }

        // Finally try as-is
        let path_buf = PathBuf::from(path);
        if path_buf.exists() {
            Some(path_buf)
        } else {
            None
        }
    }
}

impl Default for AssemblyContext {
    fn default() -> Self {
        Self::new()
    }
}
