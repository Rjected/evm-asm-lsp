//! Document management for the LSP server
//!
//! This module handles storing and updating open documents.

use analysis::analyze_stack_comments;
use ast::Program;
use parser::Parser;
use ropey::Rope;
use tower_lsp::lsp_types::*;

/// Represents an open document in the LSP
#[derive(Debug, Clone)]
pub struct Document {
    /// The document URI
    pub uri: Url,
    /// The document version
    pub version: i32,
    /// The document content as a rope (efficient string representation)
    pub content: Rope,
    /// The parsed AST (if parsing succeeded)
    pub ast: Option<Program>,
    /// Parse errors (if any)
    pub diagnostics: Vec<Diagnostic>,
}

impl Document {
    /// Create a new document
    pub fn new(uri: Url, version: i32, text: String) -> Self {
        let content = Rope::from_str(&text);
        let mut doc = Self {
            uri,
            version,
            content,
            ast: None,
            diagnostics: Vec::new(),
        };

        // Parse the document
        doc.reparse();
        doc
    }

    /// Update the document content
    pub fn update(&mut self, version: i32, changes: Vec<TextDocumentContentChangeEvent>) {
        self.version = version;

        for change in changes {
            if let Some(range) = change.range {
                // Incremental update
                let start = self.offset_from_position(range.start);
                let end = self.offset_from_position(range.end);

                self.content.remove(start..end);
                self.content.insert(start, &change.text);
            } else {
                // Full document update
                self.content = Rope::from_str(&change.text);
            }
        }

        // Reparse after update
        self.reparse();
    }

    /// Get the full text of the document
    pub fn text(&self) -> String {
        self.content.to_string()
    }

    /// Reparse the document
    fn reparse(&mut self) {
        self.diagnostics.clear();

        let text = self.text();
        let parser = Parser::new(&text);
        match parser.parse() {
            Ok(ast) => {
                // Run stack comment analysis
                let stack_result = analyze_stack_comments(&ast, &text);

                // Convert stack errors to diagnostics
                for error in stack_result.errors {
                    let position = self.position_from_offset(error.position);
                    let diagnostic = Diagnostic {
                        range: Range {
                            start: position,
                            end: Position {
                                line: position.line,
                                character: position.character + 20, // Approximate range
                            },
                        },
                        severity: Some(DiagnosticSeverity::WARNING),
                        code: Some(tower_lsp::lsp_types::NumberOrString::String(
                            "stack-comment".to_string(),
                        )),
                        code_description: None,
                        source: Some("evm-asm".to_string()),
                        message: error.message,
                        related_information: None,
                        tags: None,
                        data: None,
                    };
                    self.diagnostics.push(diagnostic);
                }

                self.ast = Some(ast);
            }
            Err(e) => {
                // Convert parse error to diagnostic
                let diagnostic = Diagnostic {
                    range: Range::default(), // TODO: Extract proper range from error
                    severity: Some(DiagnosticSeverity::ERROR),
                    code: None,
                    code_description: None,
                    source: Some("evm-asm".to_string()),
                    message: e.to_string(),
                    related_information: None,
                    tags: None,
                    data: None,
                };
                self.diagnostics.push(diagnostic);
                self.ast = None;
            }
        }
    }

    /// Convert a position to a byte offset
    fn offset_from_position(&self, position: Position) -> usize {
        let line_idx = position.line as usize;
        let char_idx = position.character as usize;

        if line_idx >= self.content.len_lines() {
            return self.content.len_chars();
        }

        let line_start = self.content.line_to_char(line_idx);
        let line = self.content.line(line_idx);

        let mut byte_offset = 0;

        for (char_offset, ch) in line.chars().enumerate() {
            if char_offset >= char_idx {
                break;
            }
            byte_offset += ch.len_utf8();
        }

        line_start + byte_offset
    }

    /// Convert a byte offset to a position
    pub fn position_from_offset(&self, offset: usize) -> Position {
        let char_offset = self.content.byte_to_char(offset);
        let line_idx = self.content.char_to_line(char_offset);
        let line_start = self.content.line_to_char(line_idx);
        let char_idx = char_offset - line_start;

        Position {
            line: line_idx as u32,
            character: char_idx as u32,
        }
    }
}
