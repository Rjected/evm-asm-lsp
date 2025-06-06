//! LSP server implementation
//!
//! This module implements the main language server using tower-lsp.

#![allow(deprecated)]

use std::{collections::HashMap, sync::Arc};

use analysis;
use ast::{Expression, Instruction, MacroDefinition, Program, Span, Statement};
use dashmap::DashMap;
use evm::{get_opcode_info, OPCODES};
use tower_lsp::{jsonrpc::Result, lsp_types::*, Client, LanguageServer, LspService, Server};
use tracing::info;

use crate::{capabilities, document::Document};

/// The main language server struct
pub struct EvmAsmLanguageServer {
    /// LSP client for sending notifications
    client: Client,
    /// Open documents
    documents: Arc<DashMap<Url, Document>>,
}

impl EvmAsmLanguageServer {
    /// Create a new language server
    pub fn new(client: Client) -> Self {
        Self {
            client,
            documents: Arc::new(DashMap::new()),
        }
    }

    /// Run the language server
    pub async fn run() {
        let stdin = tokio::io::stdin();
        let stdout = tokio::io::stdout();

        let (service, socket) = LspService::new(EvmAsmLanguageServer::new);

        Server::new(stdin, stdout, socket).serve(service).await;
    }
}

#[tower_lsp::async_trait]
impl LanguageServer for EvmAsmLanguageServer {
    async fn initialize(&self, _: InitializeParams) -> Result<InitializeResult> {
        info!("EVM ASM LSP initializing");

        Ok(InitializeResult {
            capabilities: capabilities::server_capabilities(),
            server_info: Some(ServerInfo {
                name: "evm-asm-lsp".to_string(),
                version: Some(env!("CARGO_PKG_VERSION").to_string()),
            }),
        })
    }

    async fn initialized(&self, _: InitializedParams) {
        info!("EVM ASM LSP initialized");

        self.client
            .log_message(MessageType::INFO, "EVM ASM Language Server initialized!")
            .await;
    }

    async fn shutdown(&self) -> Result<()> {
        info!("EVM ASM LSP shutting down");
        Ok(())
    }

    async fn did_open(&self, params: DidOpenTextDocumentParams) {
        let uri = params.text_document.uri;
        let version = params.text_document.version;
        let text = params.text_document.text;

        info!("Document opened: {}", uri);

        let doc = Document::new(uri.clone(), version, text);
        let diagnostics = doc.diagnostics.clone();

        self.documents.insert(uri.clone(), doc);

        // Send diagnostics
        self.client
            .publish_diagnostics(uri, diagnostics, Some(version))
            .await;
    }

    async fn did_change(&self, params: DidChangeTextDocumentParams) {
        let uri = params.text_document.uri;
        let version = params.text_document.version;

        if let Some(mut doc) = self.documents.get_mut(&uri) {
            doc.update(version, params.content_changes);
            let diagnostics = doc.diagnostics.clone();
            drop(doc); // Release the lock

            // Send updated diagnostics
            self.client
                .publish_diagnostics(uri, diagnostics, Some(version))
                .await;
        }
    }

    async fn did_close(&self, params: DidCloseTextDocumentParams) {
        let uri = params.text_document.uri;
        info!("Document closed: {}", uri);

        self.documents.remove(&uri);

        // Clear diagnostics
        self.client.publish_diagnostics(uri, vec![], None).await;
    }

    async fn hover(&self, params: HoverParams) -> Result<Option<Hover>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;
        if let Some(doc) = self.documents.get(&uri) {
            if let Some(ast) = &doc.ast {
                // Build symbol table for hover information
                let symbols = analysis::build_symbol_table(ast);

                // Find what's at the hover position
                let offset =
                    doc.content.line_to_char(position.line as usize) + position.character as usize;

                // Get the text at the current position to identify what we're hovering over
                let line = doc.content.line(position.line as usize);
                let line_text = line.to_string();

                // Enhanced hover support for symbols (constants, macros, labels)
                // This handles:
                // - Constants like OWNER_SLOT showing their values
                // - Macros like %require_owner showing parameters and type
                // - Labels like @transfer showing if they're valid jump destinations
                // - Automatic prefix handling (@label, %macro references)
                if let Some(identifier) =
                    extract_identifier_at_position(&line_text, position.character as usize)
                {
                    // Find which macro we're in (if any)
                    let macro_context = find_containing_macro(ast, offset);

                    // Check if it's a symbol (constant, macro, label)
                    if let Some(hover_content) =
                        get_symbol_hover(&symbols, &identifier, macro_context.as_deref())
                    {
                        return Ok(Some(Hover {
                            contents: HoverContents::Markup(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: hover_content,
                            }),
                            range: None,
                        }));
                    }
                }

                // Look for instructions at this position (recursively, including inside macros)
                if let Some(inst) = find_instruction_at_position(&ast.statements, offset) {
                    if let Some(info) = get_opcode_info(&inst.opcode) {
                        let mut content = format!(
                            "**{}** (0x{:02x})\n\n{}\n\n",
                            info.name, info.opcode, info.description,
                        );

                        // Add argument information
                        if let Some(args_desc) = info.args_description {
                            content.push_str(&format!("**Arguments:** {}\n\n", args_desc));
                        }

                        // Add stack effect
                        content
                            .push_str(&format!("**Stack:** {} → {}\n", info.inputs, info.outputs));

                        // Add gas information
                        if let Some(gas_calc) = info.gas_calculation {
                            content.push_str(&format!("**Gas:** {}\n", gas_calc));
                        } else {
                            content.push_str(&format!("**Gas:** {} (base cost)\n", info.gas));
                        }

                        // Add fork information
                        content.push_str(&format!("\n**Available since:** {:?}", info.since));
                        if let Some(until) = info.until {
                            content.push_str(&format!(" (removed in {:?})", until));
                        }

                        // Add notes if any
                        if let Some(notes) = info.notes {
                            content.push_str(&format!("\n\n**Note:** {}", notes));
                        }

                        return Ok(Some(Hover {
                            contents: HoverContents::Markup(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: content,
                            }),
                            range: None,
                        }));
                    }
                }

                // Look for expressions at this position (for builtin functions)
                if let Some(expr) = find_expression_at_position(&ast.statements, offset) {
                    if let Some(hover_content) = evaluate_expression_hover(expr) {
                        return Ok(Some(Hover {
                            contents: HoverContents::Markup(MarkupContent {
                                kind: MarkupKind::Markdown,
                                value: hover_content,
                            }),
                            range: None,
                        }));
                    }
                }
            }
        }

        Ok(None)
    }

    async fn completion(&self, params: CompletionParams) -> Result<Option<CompletionResponse>> {
        let uri = params.text_document_position.text_document.uri;
        let _position = params.text_document_position.position;

        if let Some(_doc) = self.documents.get(&uri) {
            let mut items = Vec::new();

            // Add opcode completions
            for (name, info) in OPCODES.iter() {
                items.push(CompletionItem {
                    label: name.clone(),
                    kind: Some(CompletionItemKind::KEYWORD),
                    detail: Some(format!("0x{:02x} - {}", info.opcode, info.description)),
                    documentation: Some(Documentation::MarkupContent(MarkupContent {
                        kind: MarkupKind::Markdown,
                        value: {
                            let mut doc = format!("{}\n\n", info.description);

                            if let Some(args_desc) = info.args_description {
                                doc.push_str(&format!("**Arguments:** {}\n\n", args_desc));
                            }

                            doc.push_str(&format!(
                                "**Stack:** {} → {}\n",
                                info.inputs, info.outputs
                            ));

                            if let Some(gas_calc) = info.gas_calculation {
                                doc.push_str(&format!("**Gas:** {}\n", gas_calc));
                            } else {
                                doc.push_str(&format!("**Gas:** {}\n", info.gas));
                            }

                            if let Some(notes) = info.notes {
                                doc.push_str(&format!("\n**Note:** {}", notes));
                            }

                            doc
                        },
                    })),
                    ..Default::default()
                });
            }

            // Add builtin function completions
            let builtins = vec![
                (".abs", "Get absolute value"),
                (".selector", "Compute 4-byte ABI selector"),
                (".keccak256", "Compute Keccak-256 hash"),
                (".sha256", "Compute SHA-256 hash"),
                (".address", "Declare contract address"),
            ];

            for (name, desc) in builtins {
                items.push(CompletionItem {
                    label: name.to_string(),
                    kind: Some(CompletionItemKind::FUNCTION),
                    detail: Some(desc.to_string()),
                    ..Default::default()
                });
            }

            // Add directive completions
            let directives = vec![
                ("#define", "Define a macro"),
                ("#include", "Include another file"),
                ("#assemble", "Assemble and include bytecode"),
                ("#pragma", "Set compiler options"),
            ];

            for (name, desc) in directives {
                items.push(CompletionItem {
                    label: name.to_string(),
                    kind: Some(CompletionItemKind::KEYWORD),
                    detail: Some(desc.to_string()),
                    ..Default::default()
                });
            }

            return Ok(Some(CompletionResponse::Array(items)));
        }

        Ok(None)
    }

    async fn goto_definition(
        &self,
        params: GotoDefinitionParams,
    ) -> Result<Option<GotoDefinitionResponse>> {
        let uri = params.text_document_position_params.text_document.uri;
        let position = params.text_document_position_params.position;

        if let Some(doc) = self.documents.get(&uri) {
            if let Some(ast) = &doc.ast {
                // Build symbol table
                let symbols = analysis::build_symbol_table(ast);

                // Get the identifier at the current position
                let line = doc.content.line(position.line as usize);
                let line_text = line.to_string();

                if let Some(identifier) =
                    extract_identifier_at_position(&line_text, position.character as usize)
                {
                    // Find which macro we're in (if any)
                    let offset = doc.content.line_to_char(position.line as usize)
                        + position.character as usize;
                    let macro_context = find_containing_macro(ast, offset);

                    // Find the symbol definition
                    if let Some(definition_location) = find_symbol_definition(
                        &symbols,
                        &identifier,
                        &uri,
                        &doc,
                        macro_context.as_deref(),
                    ) {
                        return Ok(Some(GotoDefinitionResponse::Scalar(definition_location)));
                    }
                }
            }
        }

        Ok(None)
    }

    async fn references(&self, params: ReferenceParams) -> Result<Option<Vec<Location>>> {
        let uri = params.text_document_position.text_document.uri;
        let position = params.text_document_position.position;

        if let Some(doc) = self.documents.get(&uri) {
            if let Some(ast) = &doc.ast {
                // Build symbol table
                let symbols = analysis::build_symbol_table(ast);

                // Get the identifier at the current position
                let line = doc.content.line(position.line as usize);
                let line_text = line.to_string();

                if let Some(identifier) =
                    extract_identifier_at_position(&line_text, position.character as usize)
                {
                    // Find which macro we're in (if any)
                    let offset = doc.content.line_to_char(position.line as usize)
                        + position.character as usize;
                    let macro_context = find_containing_macro(ast, offset);

                    // Find all references to this symbol
                    let references = find_symbol_references(
                        &identifier,
                        &symbols,
                        ast,
                        &uri,
                        &doc,
                        params.context.include_declaration,
                        macro_context.as_deref(),
                    );

                    if !references.is_empty() {
                        return Ok(Some(references));
                    }
                }
            }
        }

        Ok(None)
    }

    async fn document_symbol(
        &self,
        params: DocumentSymbolParams,
    ) -> Result<Option<DocumentSymbolResponse>> {
        let uri = params.text_document.uri;

        if let Some(doc) = self.documents.get(&uri) {
            if let Some(ast) = &doc.ast {
                let mut symbols = Vec::new();

                for stmt in &ast.statements {
                    match stmt {
                        Statement::Label(label) => {
                            let range = Range {
                                start: doc.position_from_offset(label.span.start),
                                end: doc.position_from_offset(label.span.end),
                            };

                            symbols.push(DocumentSymbol {
                                name: label.name.clone(),
                                detail: Some("Label".to_string()),
                                kind: SymbolKind::CONSTANT,
                                range,
                                selection_range: range,
                                children: None,
                                tags: None,
                                deprecated: None,
                            });
                        }
                        Statement::MacroDefinition(macro_def) => {
                            let (name, kind, range) = match macro_def {
                                ast::MacroDefinition::Expression { name, span, .. } => {
                                    let range = Range {
                                        start: doc.position_from_offset(span.start),
                                        end: doc.position_from_offset(span.end),
                                    };
                                    (name.clone(), "Expression Macro", range)
                                }
                                ast::MacroDefinition::Instruction { name, span, .. } => {
                                    let range = Range {
                                        start: doc.position_from_offset(span.start),
                                        end: doc.position_from_offset(span.end),
                                    };
                                    (name.clone(), "Instruction Macro", range)
                                }
                            };

                            symbols.push(DocumentSymbol {
                                name,
                                detail: Some(kind.to_string()),
                                kind: SymbolKind::FUNCTION,
                                range,
                                selection_range: range,
                                children: None,
                                tags: None,
                                deprecated: None,
                            });
                        }
                        _ => {}
                    }
                }

                return Ok(Some(DocumentSymbolResponse::Nested(symbols)));
            }
        }

        Ok(None)
    }

    async fn code_action(&self, _params: CodeActionParams) -> Result<Option<CodeActionResponse>> {
        // TODO: Implement code actions (quick fixes)
        Ok(None)
    }

    async fn semantic_tokens_full(
        &self,
        _params: SemanticTokensParams,
    ) -> Result<Option<SemanticTokensResult>> {
        // TODO: Implement semantic tokens for better syntax highlighting
        Ok(None)
    }

    async fn folding_range(&self, params: FoldingRangeParams) -> Result<Option<Vec<FoldingRange>>> {
        let uri = params.text_document.uri;

        if let Some(doc) = self.documents.get(&uri) {
            if let Some(ast) = &doc.ast {
                let mut ranges = Vec::new();

                // Find macro definitions with bodies that can be folded
                for stmt in &ast.statements {
                    if let Statement::MacroDefinition(ast::MacroDefinition::Instruction {
                        span,
                        body,
                        ..
                    }) = stmt
                    {
                        if !body.is_empty() {
                            let start = doc.position_from_offset(span.start);
                            let end = doc.position_from_offset(span.end);

                            ranges.push(FoldingRange {
                                start_line: start.line,
                                start_character: Some(start.character),
                                end_line: end.line,
                                end_character: Some(end.character),
                                kind: Some(FoldingRangeKind::Region),
                                collapsed_text: None,
                            });
                        }
                    }
                }

                return Ok(Some(ranges));
            }
        }

        Ok(None)
    }
}

/// Extract identifier at position in a line
fn extract_identifier_at_position(line: &str, char_pos: usize) -> Option<String> {
    let chars: Vec<char> = line.chars().collect();

    if char_pos >= chars.len() {
        return None;
    }

    // Find start of identifier (alphanumeric, underscore, or %)
    let mut start = char_pos;
    while start > 0 {
        let ch = chars[start - 1];
        if ch.is_alphanumeric() || ch == '_' || ch == '%' || ch == '@' || ch == '.' {
            start -= 1;
        } else {
            break;
        }
    }

    // Find end of identifier
    let mut end = char_pos;
    while end < chars.len() {
        let ch = chars[end];
        if ch.is_alphanumeric() || ch == '_' || ch == '.' {
            end += 1;
        } else {
            break;
        }
    }

    if start < end {
        let identifier: String = chars[start..end].iter().collect();
        Some(identifier)
    } else {
        None
    }
}

/// Find which macro contains the given position
fn find_containing_macro(ast: &Program, offset: usize) -> Option<String> {
    use ast::MacroDefinition;

    for stmt in &ast.statements {
        if let Statement::MacroDefinition(MacroDefinition::Instruction { name, span, .. }) = stmt {
            if offset >= span.start && offset <= span.end {
                return Some(name.clone());
            }
        }
    }
    None
}

/// Find an instruction at the given position (recursively searches inside macros)
fn find_instruction_at_position(statements: &[Statement], offset: usize) -> Option<&Instruction> {
    for stmt in statements {
        match stmt {
            Statement::Instruction(inst) => {
                let span = inst.span;
                if offset >= span.start && offset <= span.end {
                    return Some(inst);
                }
            }
            Statement::MacroDefinition(MacroDefinition::Instruction { body, span, .. }) => {
                // Recursively search inside macro bodies
                if offset >= span.start && offset <= span.end {
                    if let Some(inst) = find_instruction_at_position(body, offset) {
                        return Some(inst);
                    }
                }
            }
            Statement::MacroDefinition(_) => {}
            _ => {}
        }
    }
    None
}

/// Find an expression at the given position
fn find_expression_at_position(statements: &[Statement], offset: usize) -> Option<&Expression> {
    // We'll collect all expressions with their approximate positions
    let mut best_match: Option<(&Expression, usize)> = None;

    for stmt in statements {
        match stmt {
            Statement::Instruction(inst) => {
                // Check if the instruction has an argument expression
                if let Some(expr) = &inst.argument {
                    // Since we don't have exact spans for expressions, we'll use
                    // a heuristic: if the offset is after the instruction start
                    // and this instruction contains a builtin function, consider it
                    if offset >= inst.span.start {
                        if let Some(found) = find_expression_in_expr(expr, offset) {
                            // Update best match if this instruction is closer to the offset
                            match best_match {
                                None => best_match = Some((found, inst.span.start)),
                                Some((_, best_start)) => {
                                    if inst.span.start > best_start && inst.span.start <= offset {
                                        best_match = Some((found, inst.span.start));
                                    }
                                }
                            }
                        }
                    }
                }
            }
            Statement::MacroDefinition(macro_def) => {
                match macro_def {
                    MacroDefinition::Expression { body, span, .. } => {
                        // Check the expression value in expression macros
                        if offset >= span.start && offset <= span.end {
                            if let Some(found) = find_expression_in_expr(body, offset) {
                                return Some(found);
                            }
                        }
                    }
                    MacroDefinition::Instruction { body, span, .. } => {
                        // Recursively search inside macro bodies
                        if offset >= span.start && offset <= span.end {
                            if let Some(found) = find_expression_at_position(body, offset) {
                                return Some(found);
                            }
                        }
                    }
                }
            }
            _ => {}
        }
    }

    // Return the best match we found
    best_match.map(|(expr, _)| expr)
}

/// Find a builtin function expression within an expression tree
fn find_expression_in_expr(expr: &Expression, _offset: usize) -> Option<&Expression> {
    match expr {
        Expression::FunctionCall { name, .. } => {
            // Check if we're hovering over a builtin function
            if name.starts_with('.') {
                // Return this builtin function expression
                return Some(expr);
            }
            // Don't check arguments of non-builtin functions
            None
        }
        Expression::BinaryOp { left, right, .. } => {
            // Check left side first
            if let Some(found) = find_expression_in_expr(left, _offset) {
                return Some(found);
            }
            // Then check right side
            find_expression_in_expr(right, _offset)
        }
        _ => None,
    }
}

/// Evaluate an expression for hover information
fn evaluate_expression_hover(expr: &Expression) -> Option<String> {
    match expr {
        Expression::FunctionCall { name, args } => {
            if name.starts_with('.') {
                // Try to evaluate the builtin function
                match evaluate_builtin_for_hover(name, args) {
                    Ok(hover_content) => Some(hover_content),
                    Err(_) => {
                        // If evaluation fails, just show the function signature
                        Some(format!("**Builtin function**: `{}`", name))
                    }
                }
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Evaluate a builtin function and format the result for hover
fn evaluate_builtin_for_hover(
    name: &str,
    args: &[Expression],
) -> std::result::Result<String, String> {
    use alloy_primitives::keccak256;

    let mut content = format!("**Builtin function**: `{}`\n\n", name);

    match name {
        ".selector" => {
            content.push_str("Computes the 4-byte function selector\n\n");

            if args.len() == 1 {
                if let Expression::String(sig) = &args[0] {
                    let hash = keccak256(sig.as_bytes());
                    let selector = &hash[..4];

                    content.push_str(&format!("**Input**: `\"{}\"`\n", sig));
                    content.push_str(&format!("**Result**: `0x{}`\n", hex::encode(selector)));
                    content.push_str(&format!("**Full hash**: `0x{}`", hex::encode(hash)));
                }
            }
        }
        ".keccak256" => {
            content.push_str("Computes the Keccak-256 hash\n\n");

            if args.len() == 1 {
                if let Expression::String(data) = &args[0] {
                    let hash = keccak256(data.as_bytes());

                    content.push_str(&format!("**Input**: `\"{}\"`\n", data));
                    content.push_str(&format!("**Result**: `0x{}`", hex::encode(hash)));
                }
            }
        }
        ".topic" => {
            content.push_str("Computes the event topic (Keccak-256 hash)\n\n");

            if args.len() == 1 {
                if let Expression::String(sig) = &args[0] {
                    let hash = keccak256(sig.as_bytes());

                    content.push_str(&format!("**Event signature**: `\"{}\"`\n", sig));
                    content.push_str(&format!("**Topic**: `0x{}`", hex::encode(hash)));
                }
            }
        }
        _ => {
            return Err(format!("Unknown builtin function: {}", name));
        }
    }

    Ok(content)
}

/// Get hover content for a symbol
fn get_symbol_hover(
    symbols: &HashMap<String, analysis::Symbol>,
    identifier: &str,
    macro_context: Option<&str>,
) -> Option<String> {
    // If we have a macro context, try looking up the symbol within that macro first
    if let Some(macro_name) = macro_context {
        let scoped_name = format!("{}::{}", macro_name, identifier.trim_start_matches('@'));
        if let Some(symbol) = symbols.get(&scoped_name) {
            return Some(format_symbol_hover(symbol));
        }
    }

    // Try direct lookup
    if let Some(symbol) = symbols.get(identifier) {
        return Some(format_symbol_hover(symbol));
    }

    // Try without @ prefix for labels
    if let Some(identifier_without_at) = identifier.strip_prefix('@') {
        if let Some(symbol) = symbols.get(identifier_without_at) {
            return Some(format_symbol_hover(symbol));
        }
    }

    // Try without % prefix for macros
    if let Some(identifier_without_percent) = identifier.strip_prefix('%') {
        if let Some(symbol) = symbols.get(identifier_without_percent) {
            return Some(format_symbol_hover(symbol));
        }
    } else {
        // Try with % prefix if identifier doesn't have it
        let with_percent = format!("%{}", identifier);
        if let Some(symbol) = symbols.get(&with_percent) {
            return Some(format_symbol_hover(symbol));
        }
    }

    None
}

/// Format symbol information for hover
fn format_symbol_hover(symbol: &analysis::Symbol) -> String {
    use analysis::SymbolKind;

    let mut content = String::new();

    // Add documentation at the top if available
    if let Some(doc) = &symbol.documentation {
        content.push_str(&format!("_{}_\n\n", doc));
    }

    match &symbol.kind {
        SymbolKind::Label { is_dotted } => {
            content.push_str(&format!("**Label**: `{}`\n\n", symbol.name));
            if *is_dotted {
                content.push_str("This is a **dotted label** (no JUMPDEST emitted)\n\n");
                content.push_str("⚠️ Cannot be used as a jump destination");
            } else {
                content.push_str("Valid jump destination");
            }
        }
        SymbolKind::ExpressionMacro { params } => {
            if params.is_empty() {
                // It's a constant
                content.push_str(&format!("**Constant**: `{}`\n\n", symbol.name));
                if let Some(value) = &symbol.value {
                    content.push_str(&format!("**Value**: `{}`", value));
                }
            } else {
                // It's a parameterized macro
                content.push_str(&format!("**Expression Macro**: `{}`\n\n", symbol.name));
                content.push_str(&format!("**Parameters**: ({})\n\n", params.join(", ")));
                content.push_str("Expands to an expression when invoked");
            }
        }
        SymbolKind::InstructionMacro { params } => {
            content.push_str(&format!("**Instruction Macro**: `{}`\n\n", symbol.name));
            if !params.is_empty() {
                content.push_str(&format!("**Parameters**: ({})\n\n", params.join(", ")));
            }
            content.push_str("Expands to a sequence of instructions when invoked");
        }
        SymbolKind::Parameter => {
            content.push_str(&format!("**Parameter**: `{}`\n\n", symbol.name));
            content.push_str("Macro parameter - will be substituted with actual value");
        }
    }

    content
}

/// Find the definition location for a symbol
fn find_symbol_definition(
    symbols: &HashMap<String, analysis::Symbol>,
    identifier: &str,
    uri: &Url,
    doc: &Document,
    macro_context: Option<&str>,
) -> Option<Location> {
    // If we have a macro context, try looking up the symbol within that macro first
    if let Some(macro_name) = macro_context {
        let scoped_name = format!("{}::{}", macro_name, identifier.trim_start_matches('@'));
        if let Some(symbol) = symbols.get(&scoped_name) {
            return create_location_from_symbol(symbol, uri, doc);
        }
    }

    // Try direct lookup
    if let Some(symbol) = symbols.get(identifier) {
        return create_location_from_symbol(symbol, uri, doc);
    }

    // Try without @ prefix for labels
    if let Some(identifier_without_at) = identifier.strip_prefix('@') {
        if let Some(symbol) = symbols.get(identifier_without_at) {
            return create_location_from_symbol(symbol, uri, doc);
        }
        // Also try with dot after @
        if identifier.starts_with("@.") {
            if let Some(symbol) = symbols.get(&identifier[1..]) {
                return create_location_from_symbol(symbol, uri, doc);
            }
        }
    }

    // Try without % prefix for macros
    if let Some(identifier_without_percent) = identifier.strip_prefix('%') {
        if let Some(symbol) = symbols.get(identifier_without_percent) {
            return create_location_from_symbol(symbol, uri, doc);
        }
    } else {
        // Try with % prefix if identifier doesn't have it
        let with_percent = format!("%{}", identifier);
        if let Some(symbol) = symbols.get(&with_percent) {
            return create_location_from_symbol(symbol, uri, doc);
        }
    }

    None
}

/// Create a Location from a Symbol
fn create_location_from_symbol(
    symbol: &analysis::Symbol,
    uri: &Url,
    doc: &Document,
) -> Option<Location> {
    let start_pos = doc.position_from_offset(symbol.span.start);
    let end_pos = doc.position_from_offset(symbol.span.end);

    Some(Location {
        uri: uri.clone(),
        range: Range {
            start: start_pos,
            end: end_pos,
        },
    })
}

/// Find all references to a symbol
fn find_symbol_references(
    identifier: &str,
    symbols: &HashMap<String, analysis::Symbol>,
    ast: &Program,
    uri: &Url,
    doc: &Document,
    include_declaration: bool,
    macro_context: Option<&str>,
) -> Vec<Location> {
    let mut references = Vec::new();

    // Normalize the identifier to find the actual symbol name
    let symbol_name = normalize_symbol_name(identifier, symbols, macro_context);

    if let Some(name) = symbol_name {
        // If include_declaration is true, add the definition location
        if include_declaration {
            if let Some(symbol) = symbols.get(&name) {
                if let Some(loc) = create_location_from_symbol(symbol, uri, doc) {
                    references.push(loc);
                }
            }
        }

        // Find all usages in the AST
        find_references_in_statements(&ast.statements, &name, uri, doc, &mut references);
    }

    references
}

/// Normalize a symbol name (handle @, %, and . prefixes)
fn normalize_symbol_name(
    identifier: &str,
    symbols: &HashMap<String, analysis::Symbol>,
    macro_context: Option<&str>,
) -> Option<String> {
    // If we have a macro context, try the scoped name first
    if let Some(macro_name) = macro_context {
        let scoped_name = format!("{}::{}", macro_name, identifier.trim_start_matches('@'));
        if symbols.contains_key(&scoped_name) {
            return Some(scoped_name);
        }
    }

    // Direct match
    if symbols.contains_key(identifier) {
        return Some(identifier.to_string());
    }

    // Try without @ prefix
    if let Some(without_at) = identifier.strip_prefix('@') {
        if symbols.contains_key(without_at) {
            return Some(without_at.to_string());
        }
    }

    // Try without % prefix
    if let Some(without_percent) = identifier.strip_prefix('%') {
        if symbols.contains_key(without_percent) {
            return Some(without_percent.to_string());
        }
    } else {
        // Try with % prefix
        let with_percent = format!("%{}", identifier);
        if symbols.contains_key(&with_percent) {
            return Some(with_percent);
        }
    }

    None
}

/// Find references in a list of statements
fn find_references_in_statements(
    statements: &[Statement],
    symbol_name: &str,
    uri: &Url,
    doc: &Document,
    references: &mut Vec<Location>,
) {
    use ast::MacroDefinition;

    for stmt in statements {
        match stmt {
            Statement::Instruction(inst) => {
                // Check instruction arguments
                if let Some(arg) = &inst.argument {
                    find_references_in_expression(
                        arg,
                        symbol_name,
                        inst.span,
                        uri,
                        doc,
                        references,
                    );
                }
            }
            Statement::MacroInvocation(invoc) => {
                // Check if this invocation references the macro
                let invoc_name = invoc.name.trim_start_matches('%');
                let symbol_name_clean = symbol_name.trim_start_matches('%');

                if invoc_name == symbol_name_clean {
                    let start_pos = doc.position_from_offset(invoc.span.start);
                    let end_pos = doc.position_from_offset(invoc.span.end);
                    references.push(Location {
                        uri: uri.clone(),
                        range: Range {
                            start: start_pos,
                            end: end_pos,
                        },
                    });
                }

                // Check arguments
                for arg in &invoc.args {
                    find_references_in_expression(
                        arg,
                        symbol_name,
                        invoc.span,
                        uri,
                        doc,
                        references,
                    );
                }
            }
            Statement::MacroDefinition(macro_def) => {
                match macro_def {
                    MacroDefinition::Expression { body, span, .. } => {
                        find_references_in_expression(
                            body,
                            symbol_name,
                            *span,
                            uri,
                            doc,
                            references,
                        );
                    }
                    MacroDefinition::Instruction { body, name, .. } => {
                        // When searching within a macro, we need to handle scoped names
                        let macro_context = Some(name.as_str());
                        find_references_in_statements_with_context(
                            body,
                            symbol_name,
                            uri,
                            doc,
                            references,
                            macro_context,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

/// Find references in statements with macro context
fn find_references_in_statements_with_context(
    statements: &[Statement],
    symbol_name: &str,
    uri: &Url,
    doc: &Document,
    references: &mut Vec<Location>,
    macro_context: Option<&str>,
) {
    for stmt in statements {
        match stmt {
            Statement::Instruction(inst) => {
                // Check instruction arguments
                if let Some(arg) = &inst.argument {
                    find_references_in_expression_with_context(
                        arg,
                        symbol_name,
                        inst.span,
                        uri,
                        doc,
                        references,
                        macro_context,
                    );
                }
            }
            Statement::MacroInvocation(invoc) => {
                // Check if this invocation references the macro
                let invoc_name = invoc.name.trim_start_matches('%');
                let symbol_name_clean = symbol_name.trim_start_matches('%');

                if invoc_name == symbol_name_clean {
                    let start_pos = doc.position_from_offset(invoc.span.start);
                    let end_pos = doc.position_from_offset(invoc.span.end);
                    references.push(Location {
                        uri: uri.clone(),
                        range: Range {
                            start: start_pos,
                            end: end_pos,
                        },
                    });
                }

                // Check arguments
                for arg in &invoc.args {
                    find_references_in_expression_with_context(
                        arg,
                        symbol_name,
                        invoc.span,
                        uri,
                        doc,
                        references,
                        macro_context,
                    );
                }
            }
            Statement::MacroDefinition(macro_def) => {
                use ast::MacroDefinition;
                match macro_def {
                    MacroDefinition::Expression { body, span, .. } => {
                        find_references_in_expression_with_context(
                            body,
                            symbol_name,
                            *span,
                            uri,
                            doc,
                            references,
                            macro_context,
                        );
                    }
                    MacroDefinition::Instruction { body, .. } => {
                        find_references_in_statements_with_context(
                            body,
                            symbol_name,
                            uri,
                            doc,
                            references,
                            macro_context,
                        );
                    }
                }
            }
            _ => {}
        }
    }
}

/// Find references in an expression
fn find_references_in_expression(
    expr: &ast::Expression,
    symbol_name: &str,
    parent_span: Span,
    uri: &Url,
    doc: &Document,
    references: &mut Vec<Location>,
) {
    use ast::Expression;
    match expr {
        Expression::LabelRef(label) => {
            if label == symbol_name || format!("@{}", label) == symbol_name {
                // Use parent span as approximation since expressions don't have spans
                let start_pos = doc.position_from_offset(parent_span.start);
                let end_pos = doc.position_from_offset(parent_span.end);
                references.push(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: start_pos,
                        end: end_pos,
                    },
                });
            }
        }
        Expression::Identifier(ident) => {
            if ident == symbol_name {
                let start_pos = doc.position_from_offset(parent_span.start);
                let end_pos = doc.position_from_offset(parent_span.end);
                references.push(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: start_pos,
                        end: end_pos,
                    },
                });
            }
        }
        Expression::BinaryOp { left, right, .. } => {
            find_references_in_expression(left, symbol_name, parent_span, uri, doc, references);
            find_references_in_expression(right, symbol_name, parent_span, uri, doc, references);
        }
        Expression::FunctionCall { args, .. } => {
            for arg in args {
                find_references_in_expression(arg, symbol_name, parent_span, uri, doc, references);
            }
        }
        _ => {}
    }
}

/// Find references in an expression with macro context
fn find_references_in_expression_with_context(
    expr: &ast::Expression,
    symbol_name: &str,
    parent_span: Span,
    uri: &Url,
    doc: &Document,
    references: &mut Vec<Location>,
    macro_context: Option<&str>,
) {
    use ast::Expression;
    match expr {
        Expression::LabelRef(label) => {
            // Check if this matches our symbol, considering macro context
            let matches = if let Some(macro_name) = macro_context {
                // If we're looking for a scoped name
                if symbol_name.contains("::") {
                    let scoped_label = format!("{}::{}", macro_name, label);
                    scoped_label == symbol_name
                        || format!("{}::@{}", macro_name, label) == symbol_name
                } else {
                    // Looking for a non-scoped name within a macro
                    label == symbol_name || format!("@{}", label) == symbol_name
                }
            } else {
                label == symbol_name || format!("@{}", label) == symbol_name
            };

            if matches {
                let start_pos = doc.position_from_offset(parent_span.start);
                let end_pos = doc.position_from_offset(parent_span.end);
                references.push(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: start_pos,
                        end: end_pos,
                    },
                });
            }
        }
        Expression::Identifier(ident) => {
            if ident == symbol_name {
                let start_pos = doc.position_from_offset(parent_span.start);
                let end_pos = doc.position_from_offset(parent_span.end);
                references.push(Location {
                    uri: uri.clone(),
                    range: Range {
                        start: start_pos,
                        end: end_pos,
                    },
                });
            }
        }
        Expression::BinaryOp { left, right, .. } => {
            find_references_in_expression_with_context(
                left,
                symbol_name,
                parent_span,
                uri,
                doc,
                references,
                macro_context,
            );
            find_references_in_expression_with_context(
                right,
                symbol_name,
                parent_span,
                uri,
                doc,
                references,
                macro_context,
            );
        }
        Expression::FunctionCall { args, .. } => {
            for arg in args {
                find_references_in_expression_with_context(
                    arg,
                    symbol_name,
                    parent_span,
                    uri,
                    doc,
                    references,
                    macro_context,
                );
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use analysis::{Symbol, SymbolKind};
    use ast::Span;

    use super::*;
    use crate::document::Document;

    #[test]
    fn test_extract_identifier_at_position() {
        let line = "    push OWNER_SLOT  ; [slot, caller]";

        // Test various positions within "OWNER_SLOT" (starts at position 9)
        assert_eq!(
            extract_identifier_at_position(line, 9),
            Some("OWNER_SLOT".to_string())
        );
        assert_eq!(
            extract_identifier_at_position(line, 10),
            Some("OWNER_SLOT".to_string())
        );
        assert_eq!(
            extract_identifier_at_position(line, 18),
            Some("OWNER_SLOT".to_string())
        );

        // Test positions outside the identifier
        assert_eq!(
            extract_identifier_at_position(line, 4),
            Some("push".to_string())
        ); // "push"
        assert_eq!(extract_identifier_at_position(line, 20), None); // After OWNER_SLOT (two spaces)

        // Test with special prefixes
        let line2 = "    %require_owner";
        assert_eq!(
            extract_identifier_at_position(line2, 5),
            Some("%require_owner".to_string())
        );

        let line3 = "    jump @transfer";
        assert_eq!(
            extract_identifier_at_position(line3, 10),
            Some("@transfer".to_string())
        );

        let line4 = "    jump @.deploy";
        assert_eq!(
            extract_identifier_at_position(line4, 10),
            Some("@.deploy".to_string())
        );
    }

    #[test]
    fn test_get_symbol_hover() {
        let mut symbols = HashMap::new();

        // Add a constant
        symbols.insert(
            "OWNER_SLOT".to_string(),
            Symbol {
                name: "OWNER_SLOT".to_string(),
                kind: SymbolKind::ExpressionMacro { params: vec![] },
                span: Span::empty(),
                scope: 0,
                value: Some("0".to_string()),
                documentation: None,
            },
        );

        // Add a macro
        symbols.insert(
            "%require_owner".to_string(),
            Symbol {
                name: "%require_owner".to_string(),
                kind: SymbolKind::InstructionMacro { params: vec![] },
                span: Span::empty(),
                scope: 0,
                value: None,
                documentation: Some("Ensures caller is the owner".to_string()),
            },
        );

        // Add a label
        symbols.insert(
            "transfer".to_string(),
            Symbol {
                name: "transfer".to_string(),
                kind: SymbolKind::Label { is_dotted: false },
                span: Span::empty(),
                scope: 0,
                value: None,
                documentation: None,
            },
        );

        // Test direct lookup
        assert!(get_symbol_hover(&symbols, "OWNER_SLOT", None).is_some());
        assert!(get_symbol_hover(&symbols, "%require_owner", None).is_some());

        // Test lookup with @ prefix
        assert!(get_symbol_hover(&symbols, "@transfer", None).is_some());

        // Test lookup without % prefix
        assert!(get_symbol_hover(&symbols, "require_owner", None).is_some());
    }

    #[test]
    fn test_format_symbol_hover() {
        // Test constant
        let constant = Symbol {
            name: "BASE_FEE".to_string(),
            kind: SymbolKind::ExpressionMacro { params: vec![] },
            span: Span::empty(),
            scope: 0,
            value: Some("100".to_string()),
            documentation: None,
        };
        let hover = format_symbol_hover(&constant);
        assert!(hover.contains("**Constant**: `BASE_FEE`"));
        assert!(hover.contains("**Value**: `100`"));

        // Test constant with documentation
        let documented_constant = Symbol {
            name: "OWNER_SLOT".to_string(),
            kind: SymbolKind::ExpressionMacro { params: vec![] },
            span: Span::empty(),
            scope: 0,
            value: Some("0".to_string()),
            documentation: Some("Storage slot for the contract owner address".to_string()),
        };
        let hover = format_symbol_hover(&documented_constant);
        assert!(hover.contains("_Storage slot for the contract owner address_"));
        assert!(hover.contains("**Constant**: `OWNER_SLOT`"));
        assert!(hover.contains("**Value**: `0`"));

        // Test parameterized macro
        let macro_sym = Symbol {
            name: "%add".to_string(),
            kind: SymbolKind::ExpressionMacro {
                params: vec!["a".to_string(), "b".to_string()],
            },
            span: Span::empty(),
            scope: 0,
            value: None,
            documentation: None,
        };
        let hover = format_symbol_hover(&macro_sym);
        assert!(hover.contains("**Expression Macro**: `%add`"));
        assert!(hover.contains("**Parameters**: (a, b)"));

        // Test dotted label with documentation
        let label = Symbol {
            name: ".deploy".to_string(),
            kind: SymbolKind::Label { is_dotted: true },
            span: Span::empty(),
            scope: 0,
            value: None,
            documentation: Some(
                "Deployment section\nThis label marks the start of deployment-specific code"
                    .to_string(),
            ),
        };
        let hover = format_symbol_hover(&label);
        assert!(hover.contains("_Deployment section"));
        assert!(hover.contains("This label marks the start of deployment-specific code_"));
        assert!(hover.contains("**Label**: `.deploy`"));
        assert!(hover.contains("dotted label"));
        assert!(hover.contains("Cannot be used as a jump destination"));
    }

    #[test]
    fn test_find_symbol_definition() {
        let mut symbols = HashMap::new();

        // Add test symbols with spans
        symbols.insert(
            "main".to_string(),
            Symbol {
                name: "main".to_string(),
                kind: SymbolKind::Label { is_dotted: false },
                span: Span::new(5, 9, 2, 1), // "main" at position 5-9
                scope: 0,
                value: None,
                documentation: None,
            },
        );

        symbols.insert(
            "%require_owner".to_string(),
            Symbol {
                name: "%require_owner".to_string(),
                kind: SymbolKind::InstructionMacro { params: vec![] },
                span: Span::new(22, 36, 5, 1), // "%require_owner" at position 22-36
                scope: 0,
                value: None,
                documentation: None,
            },
        );

        // Create a dummy document
        let uri = Url::parse("file:///test.eas").unwrap();
        let content = "test\nmain:\ntest\ntest\n%require_owner\n".to_string();
        let doc = Document::new(uri.clone(), 0, content);

        // Test finding label definition
        assert!(find_symbol_definition(&symbols, "@main", &uri, &doc, None).is_some());
        assert!(find_symbol_definition(&symbols, "main", &uri, &doc, None).is_some());

        // Test finding macro definition
        assert!(find_symbol_definition(&symbols, "%require_owner", &uri, &doc, None).is_some());
        assert!(find_symbol_definition(&symbols, "require_owner", &uri, &doc, None).is_some());

        // Test non-existent symbol
        assert!(find_symbol_definition(&symbols, "@nonexistent", &uri, &doc, None).is_none());
    }

    #[test]
    fn test_normalize_symbol_name() {
        let mut symbols = HashMap::new();
        symbols.insert(
            "transfer".to_string(),
            Symbol {
                name: "transfer".to_string(),
                kind: SymbolKind::Label { is_dotted: false },
                span: Span::empty(),
                scope: 0,
                value: None,
                documentation: None,
            },
        );
        symbols.insert(
            "%macro".to_string(),
            Symbol {
                name: "%macro".to_string(),
                kind: SymbolKind::InstructionMacro { params: vec![] },
                span: Span::empty(),
                scope: 0,
                value: None,
                documentation: None,
            },
        );

        // Test label normalization
        assert_eq!(
            normalize_symbol_name("@transfer", &symbols, None),
            Some("transfer".to_string())
        );
        assert_eq!(
            normalize_symbol_name("transfer", &symbols, None),
            Some("transfer".to_string())
        );

        // Test macro normalization
        assert_eq!(
            normalize_symbol_name("%macro", &symbols, None),
            Some("%macro".to_string())
        );
        assert_eq!(
            normalize_symbol_name("macro", &symbols, None),
            Some("%macro".to_string())
        );

        // Test non-existent
        assert_eq!(normalize_symbol_name("@nonexistent", &symbols, None), None);
    }

    #[test]
    fn test_macro_scoped_hover() {
        let mut symbols = HashMap::new();

        // Add a label inside a macro
        symbols.insert(
            "%require_owner::ok".to_string(),
            Symbol {
                name: "ok".to_string(),
                kind: SymbolKind::Label { is_dotted: false },
                span: Span::empty(),
                scope: 0,
                value: None,
                documentation: Some("Label inside macro".to_string()),
            },
        );

        // Test hover within macro context
        let hover = get_symbol_hover(&symbols, "@ok", Some("%require_owner"));
        assert!(hover.is_some());
        let hover_text = hover.unwrap();
        assert!(hover_text.contains("Label inside macro"));
        assert!(hover_text.contains("**Label**: `ok`"));
    }

    #[test]
    fn test_find_containing_macro() {
        let source = r#"
#define %require_owner {
    caller
    jumpi @ok
  ok:
    jumpdest
}

main:
    %require_owner
    stop
"#;
        let parser = parser::Parser::new(source);
        let ast = parser.parse().expect("Failed to parse");

        // Position within the macro (on the 'jumpi @ok' line)
        let within_macro_offset = source.find("jumpi @ok").unwrap();
        let macro_name = find_containing_macro(&ast, within_macro_offset);
        assert_eq!(macro_name, Some("%require_owner".to_string()));

        // Position outside the macro (on 'main:')
        let outside_macro_offset = source.find("main:").unwrap();
        let macro_name = find_containing_macro(&ast, outside_macro_offset);
        assert_eq!(macro_name, None);
    }
}
