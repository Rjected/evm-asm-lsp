//! Analysis module for semantic analysis of EVM assembly
//!
//! This module provides utilities for analyzing EVM assembly code,
//! including symbol resolution, type checking, and validation.

use std::collections::{HashMap, HashSet};

use anyhow::{bail, Result};
use evm_asm_ast::*;
use evm_asm_evm::{is_opcode_valid_in_fork, Fork};

pub mod evaluator;
pub use evaluator::{evaluate_constants, ExpressionEvaluator, Value};

/// Symbol information
#[derive(Debug, Clone)]
pub struct Symbol {
    pub name: String,
    pub kind: SymbolKind,
    pub span: Span,
    pub scope: ScopeId,
    pub value: Option<String>,
    pub documentation: Option<String>,
}

/// Types of symbols
#[derive(Debug, Clone, PartialEq)]
pub enum SymbolKind {
    Label { is_dotted: bool },
    ExpressionMacro { params: Vec<String> },
    InstructionMacro { params: Vec<String> },
    Parameter,
}

/// Scope identifier
pub type ScopeId = usize;

/// Symbol table for tracking definitions and references
pub struct SymbolTable {
    symbols: HashMap<String, Symbol>,
    scopes: Vec<Scope>,
    current_scope: ScopeId,
}

/// A scope in the symbol table
struct Scope {
    parent: Option<ScopeId>,
    symbols: HashSet<String>,
}

impl SymbolTable {
    /// Create a new symbol table
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            scopes: vec![Scope {
                parent: None,
                symbols: HashSet::new(),
            }],
            current_scope: 0,
        }
    }

    /// Enter a new scope
    pub fn enter_scope(&mut self) -> ScopeId {
        let new_scope_id = self.scopes.len();
        self.scopes.push(Scope {
            parent: Some(self.current_scope),
            symbols: HashSet::new(),
        });
        self.current_scope = new_scope_id;
        new_scope_id
    }

    /// Exit the current scope
    pub fn exit_scope(&mut self) {
        if let Some(parent) = self.scopes[self.current_scope].parent {
            self.current_scope = parent;
        }
    }

    /// Define a symbol in the current scope
    pub fn define(
        &mut self,
        name: String,
        kind: SymbolKind,
        span: Span,
        value: Option<String>,
        documentation: Option<String>,
    ) -> Result<()> {
        // Check if already defined in current scope
        if self.scopes[self.current_scope].symbols.contains(&name) {
            bail!("Symbol '{}' already defined in current scope", name);
        }

        // Check if it's a global symbol (starts with uppercase)
        let is_global = name.chars().next().map_or(false, |c| c.is_uppercase());

        if is_global {
            // Check if already defined globally
            if self.symbols.contains_key(&name) {
                bail!("Global symbol '{}' already defined", name);
            }
        }

        let symbol = Symbol {
            name: name.clone(),
            kind,
            span,
            scope: self.current_scope,
            value,
            documentation,
        };

        self.symbols.insert(name.clone(), symbol);
        self.scopes[self.current_scope].symbols.insert(name);

        Ok(())
    }

    /// Look up a symbol
    pub fn lookup(&self, name: &str) -> Option<&Symbol> {
        self.symbols.get(name)
    }

    /// Look up a symbol in the current scope chain
    pub fn lookup_in_scope(&self, name: &str) -> Option<&Symbol> {
        let mut scope_id = Some(self.current_scope);

        while let Some(id) = scope_id {
            if self.scopes[id].symbols.contains(name) {
                return self.symbols.get(name);
            }
            scope_id = self.scopes[id].parent;
        }

        None
    }
}

/// Analyzer for EVM assembly programs
pub struct Analyzer {
    symbol_table: SymbolTable,
    target_fork: Fork,
    diagnostics: Vec<Diagnostic>,
}

/// A diagnostic message
#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub message: String,
    pub span: Span,
}

/// Diagnostic severity levels
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Info,
}

impl Analyzer {
    /// Create a new analyzer
    pub fn new(target_fork: Fork) -> Self {
        Self {
            symbol_table: SymbolTable::new(),
            target_fork,
            diagnostics: Vec::new(),
        }
    }

    /// Analyze a program
    pub fn analyze(&mut self, program: &Program) -> Result<Vec<Diagnostic>> {
        // First pass: collect all definitions
        for stmt in &program.statements {
            self.collect_definitions(stmt)?;
        }

        // Second pass: validate and check references
        for stmt in &program.statements {
            self.analyze_statement(stmt)?;
        }

        Ok(self.diagnostics.clone())
    }

    /// Collect symbol definitions
    fn collect_definitions(&mut self, stmt: &Statement) -> Result<()> {
        match stmt {
            Statement::Label(label) => {
                self.symbol_table.define(
                    label.name.clone(),
                    SymbolKind::Label {
                        is_dotted: label.is_dotted,
                    },
                    label.span,
                    None,
                    None,
                )?;
            }
            Statement::MacroDefinition(macro_def) => {
                match macro_def {
                    MacroDefinition::Expression {
                        name,
                        params,
                        span,
                        body: _,
                    } => {
                        // For constants, we'll evaluate later with full context
                        self.symbol_table.define(
                            name.clone(),
                            SymbolKind::ExpressionMacro {
                                params: params.clone(),
                            },
                            *span,
                            None, // Will be filled in after evaluation
                            None,
                        )?;
                    }
                    MacroDefinition::Instruction {
                        name, params, span, ..
                    } => {
                        self.symbol_table.define(
                            name.clone(),
                            SymbolKind::InstructionMacro {
                                params: params.clone(),
                            },
                            *span,
                            None,
                            None,
                        )?;
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Analyze a statement
    fn analyze_statement(&mut self, stmt: &Statement) -> Result<()> {
        match stmt {
            Statement::Instruction(inst) => {
                self.analyze_instruction(inst)?;
            }
            Statement::MacroInvocation(invoc) => {
                self.analyze_macro_invocation(invoc)?;
            }
            Statement::MacroDefinition(macro_def) => {
                match macro_def {
                    MacroDefinition::Instruction { body, params, .. } => {
                        // Enter new scope for macro parameters
                        self.symbol_table.enter_scope();

                        // Define parameters in local scope
                        for param in params {
                            self.symbol_table.define(
                                param.clone(),
                                SymbolKind::Parameter,
                                Span::empty(),
                                None,
                                None,
                            )?;
                        }

                        // Analyze macro body
                        for stmt in body {
                            self.analyze_statement(stmt)?;
                        }

                        self.symbol_table.exit_scope();
                    }
                    MacroDefinition::Expression { body, params, .. } => {
                        // Enter new scope for macro parameters
                        self.symbol_table.enter_scope();

                        // Define parameters in local scope
                        for param in params {
                            self.symbol_table.define(
                                param.clone(),
                                SymbolKind::Parameter,
                                Span::empty(),
                                None,
                                None,
                            )?;
                        }

                        // Analyze expression
                        self.analyze_expression(body)?;

                        self.symbol_table.exit_scope();
                    }
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Analyze an instruction
    fn analyze_instruction(&mut self, inst: &Instruction) -> Result<()> {
        // Check if opcode is valid in target fork
        if !is_opcode_valid_in_fork(&inst.opcode, self.target_fork) {
            self.diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                message: format!(
                    "Opcode '{}' is not available in target fork {:?}",
                    inst.opcode, self.target_fork
                ),
                span: inst.span,
            });
        }

        // Analyze argument if present
        if let Some(arg) = &inst.argument {
            self.analyze_expression(arg)?;
        }

        // Special validation for JUMP/JUMPI
        if inst.opcode == "JUMP" || inst.opcode == "JUMPI" {
            if let Some(Expression::LabelRef(label)) = &inst.argument {
                if let Some(symbol) = self.symbol_table.lookup(label) {
                    if let SymbolKind::Label { is_dotted } = symbol.kind {
                        if is_dotted {
                            self.diagnostics.push(Diagnostic {
                                severity: DiagnosticSeverity::Error,
                                message: format!("Cannot jump to dotted label '{}'", label),
                                span: inst.span,
                            });
                        }
                    }
                }
            }
        }

        Ok(())
    }

    /// Analyze a macro invocation
    fn analyze_macro_invocation(&mut self, invoc: &MacroInvocation) -> Result<()> {
        if let Some(symbol) = self.symbol_table.lookup(&invoc.name) {
            match &symbol.kind {
                SymbolKind::InstructionMacro { params } => {
                    if invoc.args.len() != params.len() {
                        self.diagnostics.push(Diagnostic {
                            severity: DiagnosticSeverity::Error,
                            message: format!(
                                "Macro '{}' expects {} arguments, got {}",
                                invoc.name,
                                params.len(),
                                invoc.args.len()
                            ),
                            span: invoc.span,
                        });
                    }
                }
                _ => {
                    self.diagnostics.push(Diagnostic {
                        severity: DiagnosticSeverity::Error,
                        message: format!("'{}' is not an instruction macro", invoc.name),
                        span: invoc.span,
                    });
                }
            }
        } else {
            self.diagnostics.push(Diagnostic {
                severity: DiagnosticSeverity::Error,
                message: format!("Undefined macro '{}'", invoc.name),
                span: invoc.span,
            });
        }

        // Analyze arguments
        for arg in &invoc.args {
            self.analyze_expression(arg)?;
        }

        Ok(())
    }

    /// Analyze an expression
    fn analyze_expression(&mut self, expr: &Expression) -> Result<()> {
        match expr {
            Expression::LabelRef(name) => {
                if self.symbol_table.lookup(name).is_none() {
                    self.diagnostics.push(Diagnostic {
                        severity: DiagnosticSeverity::Warning,
                        message: format!("Reference to undefined label '{}'", name),
                        span: Span::empty(), // TODO: Add span to expressions
                    });
                }
            }
            Expression::ParamRef(name) => {
                if self.symbol_table.lookup_in_scope(name).is_none() {
                    self.diagnostics.push(Diagnostic {
                        severity: DiagnosticSeverity::Error,
                        message: format!("Undefined parameter '${}'", name),
                        span: Span::empty(), // TODO: Add span to expressions
                    });
                }
            }
            Expression::Identifier(name) => {
                // Check if it's a defined macro
                if !name.starts_with('.') && self.symbol_table.lookup(name).is_none() {
                    self.diagnostics.push(Diagnostic {
                        severity: DiagnosticSeverity::Warning,
                        message: format!("Reference to undefined identifier '{}'", name),
                        span: Span::empty(), // TODO: Add span to expressions
                    });
                }
            }
            Expression::BinaryOp { left, right, .. } => {
                self.analyze_expression(left)?;
                self.analyze_expression(right)?;
            }
            Expression::FunctionCall { name, args, .. } => {
                // Check builtin functions
                let builtins = [".abs", ".selector", ".keccak256", ".sha256", ".address"];
                if !builtins.contains(&name.as_str()) && self.symbol_table.lookup(name).is_none() {
                    self.diagnostics.push(Diagnostic {
                        severity: DiagnosticSeverity::Error,
                        message: format!("Unknown function '{}'", name),
                        span: Span::empty(), // TODO: Add span to expressions
                    });
                }

                for arg in args {
                    self.analyze_expression(arg)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// Build a symbol table from an AST
pub fn build_symbol_table(ast: &Program) -> HashMap<String, Symbol> {
    let mut symbols = HashMap::new();

    // First, evaluate all constants to resolve dependencies
    let constants = evaluate_constants(ast);

    // Collect all symbols including those in macro bodies
    collect_all_symbols(&ast.statements, &mut symbols, None, &constants);

    symbols
}

/// Recursively collect all symbols from statements
fn collect_all_symbols(
    statements: &[Statement],
    symbols: &mut HashMap<String, Symbol>,
    macro_context: Option<&str>,
    constants: &HashMap<String, Value>,
) {
    for (i, stmt) in statements.iter().enumerate() {
        // Look for documentation comments above this statement
        let doc = extract_documentation_comment(statements, i);

        match stmt {
            Statement::Label(label) => {
                // Store label with macro context if inside a macro
                let symbol_name = if let Some(macro_name) = macro_context {
                    format!("{}::{}", macro_name, label.name)
                } else {
                    label.name.clone()
                };

                symbols.insert(
                    symbol_name.clone(),
                    Symbol {
                        name: label.name.clone(),
                        kind: SymbolKind::Label {
                            is_dotted: label.is_dotted,
                        },
                        span: label.span,
                        scope: 0,
                        value: None,
                        documentation: doc.clone(),
                    },
                );

                // Also store without context for easier lookup
                if macro_context.is_some() && !symbols.contains_key(&label.name) {
                    symbols.insert(
                        label.name.clone(),
                        Symbol {
                            name: label.name.clone(),
                            kind: SymbolKind::Label {
                                is_dotted: label.is_dotted,
                            },
                            span: label.span,
                            scope: 0,
                            value: None,
                            documentation: doc,
                        },
                    );
                }
            }
            Statement::MacroDefinition(macro_def) => {
                match macro_def {
                    MacroDefinition::Expression {
                        name,
                        params,
                        span,
                        body: _,
                    } => {
                        // For constants, use the pre-evaluated value
                        let value = if params.is_empty() {
                            constants.get(name).map(|v| v.to_display_string())
                        } else {
                            None
                        };

                        symbols.insert(
                            name.clone(),
                            Symbol {
                                name: name.clone(),
                                kind: SymbolKind::ExpressionMacro {
                                    params: params.clone(),
                                },
                                span: *span,
                                scope: 0,
                                value,
                                documentation: doc,
                            },
                        );
                    }
                    MacroDefinition::Instruction {
                        name,
                        params,
                        span,
                        body,
                    } => {
                        symbols.insert(
                            name.clone(),
                            Symbol {
                                name: name.clone(),
                                kind: SymbolKind::InstructionMacro {
                                    params: params.clone(),
                                },
                                span: *span,
                                scope: 0,
                                value: None,
                                documentation: doc,
                            },
                        );

                        // Recursively collect symbols from macro body
                        collect_all_symbols(body, symbols, Some(name), constants);
                    }
                }
            }
            _ => {}
        }
    }
}

/// Extract documentation comment that appears before a statement
fn extract_documentation_comment(statements: &[Statement], index: usize) -> Option<String> {
    if index == 0 {
        return None;
    }

    let mut comments = Vec::new();
    let mut i = index - 1;

    // Walk backwards collecting consecutive comment lines
    loop {
        match &statements[i] {
            Statement::Comment(text) => {
                // Only include comments that start with ;; (documentation comments)
                // The lexer already strips one ;, so we check for ;;
                let trimmed = text.trim_start();
                if trimmed.starts_with(";;") {
                    // Remove the ;; prefix and trim
                    let doc_text = trimmed.trim_start_matches(';').trim();
                    comments.push(doc_text.to_string());
                } else if trimmed.starts_with(";") {
                    // Single ; means two original semicolons - still a doc comment
                    let doc_text = trimmed.trim_start_matches(';').trim();
                    comments.push(doc_text.to_string());
                } else {
                    // Stop if we hit a non-documentation comment
                    break;
                }
            }
            _ => break, // Stop if we hit a non-comment
        }

        if i == 0 {
            break;
        }
        i -= 1;
    }

    if comments.is_empty() {
        None
    } else {
        // Reverse since we collected backwards
        comments.reverse();
        Some(comments.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use evm_asm_parser::Parser;

    use super::*;

    #[test]
    fn test_build_symbol_table() {
        let source = r#"
#define OWNER_SLOT = 0
#define BALANCE_SLOT = 1
#define BASE_FEE = 100
#define COMPUTED = (50 + 50)

#define %require_owner {
    caller
    push OWNER_SLOT
    sload
    eq
    jumpi @ok
    push 0
    push 0
    revert
  ok:
    jumpdest
}

main:
    push BASE_FEE
    %require_owner
    jump @transfer

.transfer:
    push BALANCE_SLOT
    sload
    stop
"#;

        let parser = Parser::new(source);
        let ast = parser.parse().expect("Failed to parse");
        let symbols = build_symbol_table(&ast);

        // Test constants
        assert!(symbols.contains_key("OWNER_SLOT"));
        assert!(symbols.contains_key("BALANCE_SLOT"));
        assert!(symbols.contains_key("BASE_FEE"));
        assert!(symbols.contains_key("COMPUTED"));

        // Test values
        let owner_slot = symbols.get("OWNER_SLOT").unwrap();
        assert_eq!(owner_slot.value.as_ref().unwrap(), "0x0");

        let base_fee = symbols.get("BASE_FEE").unwrap();
        assert_eq!(base_fee.value.as_ref().unwrap(), "0x64");

        let computed = symbols.get("COMPUTED").unwrap();
        assert_eq!(computed.value.as_ref().unwrap(), "0x64");

        // Test macros
        assert!(symbols.contains_key("%require_owner"));
        let macro_sym = symbols.get("%require_owner").unwrap();
        match &macro_sym.kind {
            SymbolKind::InstructionMacro { params } => {
                assert_eq!(params.len(), 0);
            }
            _ => panic!("Expected instruction macro"),
        }

        // Test labels
        assert!(symbols.contains_key("main"));
        assert!(symbols.contains_key(".transfer"));

        let main_label = symbols.get("main").unwrap();
        match &main_label.kind {
            SymbolKind::Label { is_dotted } => {
                assert!(!is_dotted);
            }
            _ => panic!("Expected label"),
        }

        let transfer_label = symbols.get(".transfer").unwrap();
        match &transfer_label.kind {
            SymbolKind::Label { is_dotted } => {
                assert!(is_dotted);
            }
            _ => panic!("Expected dotted label"),
        }
    }

    #[test]
    fn test_documentation_extraction() {
        let source = r#"
;;; This is a documentation comment
;;; It spans multiple lines
#define DOCUMENTED_CONST = 42

; This is a regular comment
#define UNDOCUMENTED_CONST = 100

;;; Documentation for a macro
;;; With detailed explanation
#define %documented_macro {
    push 1
}

;;; Label documentation
main:
    stop
"#;

        let parser = Parser::new(source);
        let ast = parser.parse().expect("Failed to parse");
        let symbols = build_symbol_table(&ast);

        // Check documented constant
        let doc_const = symbols.get("DOCUMENTED_CONST").unwrap();
        assert!(
            doc_const.documentation.is_some(),
            "Expected documentation for DOCUMENTED_CONST"
        );
        let doc = doc_const.documentation.as_ref().unwrap();
        assert!(doc.contains("This is a documentation comment"));
        assert!(doc.contains("It spans multiple lines"));

        // Check undocumented constant
        let undoc_const = symbols.get("UNDOCUMENTED_CONST").unwrap();
        assert!(undoc_const.documentation.is_none());

        // Check documented macro
        let doc_macro = symbols.get("%documented_macro").unwrap();
        assert!(doc_macro.documentation.is_some());
        let doc = doc_macro.documentation.as_ref().unwrap();
        assert!(doc.contains("Documentation for a macro"));
        assert!(doc.contains("With detailed explanation"));

        // Check documented label
        let doc_label = symbols.get("main").unwrap();
        assert!(doc_label.documentation.is_some());
        let doc = doc_label.documentation.as_ref().unwrap();
        assert!(doc.contains("Label documentation"));
    }

    #[test]
    fn test_macro_scoped_labels() {
        let source = r#"
#define %require_owner {
    caller           ; [caller]
    push OWNER_SLOT  ; [slot, caller]
    sload            ; [owner, caller]
    eq               ; [is_owner]
    jumpi @ok        ; []

    push 0           ; [0]
    push 0           ; [0, 0]
    revert           ; []

  ok:
    jumpdest
}

#define %another_macro {
  ok:
    jumpdest
    push 1
}

main:
    %require_owner
    jump @end

end:
    stop
"#;

        let parser = Parser::new(source);
        let ast = parser.parse().expect("Failed to parse");
        let symbols = build_symbol_table(&ast);

        // Check that we have both scoped and unscoped versions of labels
        assert!(
            symbols.contains_key("ok"),
            "Should have unscoped 'ok' label"
        );
        assert!(
            symbols.contains_key("%require_owner::ok"),
            "Should have scoped 'ok' label in %require_owner"
        );
        assert!(
            symbols.contains_key("%another_macro::ok"),
            "Should have scoped 'ok' label in %another_macro"
        );

        // Check that we have global labels
        assert!(symbols.contains_key("main"));
        assert!(symbols.contains_key("end"));
    }
}
