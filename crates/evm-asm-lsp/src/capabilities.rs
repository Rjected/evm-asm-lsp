//! LSP server capabilities
//! 
//! This module defines what features our language server supports.

use tower_lsp::lsp_types::*;

/// Get the server capabilities
pub fn server_capabilities() -> ServerCapabilities {
    ServerCapabilities {
        // Text document sync with incremental updates
        text_document_sync: Some(TextDocumentSyncCapability::Options(
            TextDocumentSyncOptions {
                open_close: Some(true),
                change: Some(TextDocumentSyncKind::INCREMENTAL),
                will_save: None,
                will_save_wait_until: None,
                save: Some(TextDocumentSyncSaveOptions::Supported(true)),
            }
        )),
        
        // Hover support
        hover_provider: Some(HoverProviderCapability::Simple(true)),
        
        // Completion support
        completion_provider: Some(CompletionOptions {
            resolve_provider: Some(false),
            trigger_characters: Some(vec![
                ".".to_string(),
                "@".to_string(),
                "$".to_string(),
                "%".to_string(),
            ]),
            all_commit_characters: None,
            work_done_progress_options: WorkDoneProgressOptions::default(),
            completion_item: None,
        }),
        
        // Definition support
        definition_provider: Some(OneOf::Left(true)),
        
        // References support
        references_provider: Some(OneOf::Left(true)),
        
        // Document highlight support
        document_highlight_provider: Some(OneOf::Left(true)),
        
        // Document symbol support
        document_symbol_provider: Some(OneOf::Left(true)),
        
        // Workspace symbol support
        workspace_symbol_provider: Some(OneOf::Left(true)),
        
        // Code action support (for quick fixes)
        code_action_provider: Some(CodeActionProviderCapability::Simple(true)),
        
        // Semantic tokens for syntax highlighting
        semantic_tokens_provider: Some(
            SemanticTokensServerCapabilities::SemanticTokensOptions(
                SemanticTokensOptions {
                    legend: SemanticTokensLegend {
                        token_types: vec![
                            SemanticTokenType::KEYWORD,
                            SemanticTokenType::OPERATOR,
                            SemanticTokenType::NUMBER,
                            SemanticTokenType::STRING,
                            SemanticTokenType::COMMENT,
                            SemanticTokenType::FUNCTION,
                            SemanticTokenType::MACRO,
                            SemanticTokenType::PARAMETER,
                            SemanticTokenType::VARIABLE,
                            SemanticTokenType::TYPE,
                        ],
                        token_modifiers: vec![
                            SemanticTokenModifier::DECLARATION,
                            SemanticTokenModifier::DEFINITION,
                            SemanticTokenModifier::READONLY,
                            SemanticTokenModifier::STATIC,
                            SemanticTokenModifier::DEPRECATED,
                            SemanticTokenModifier::ABSTRACT,
                            SemanticTokenModifier::ASYNC,
                            SemanticTokenModifier::MODIFICATION,
                            SemanticTokenModifier::DOCUMENTATION,
                            SemanticTokenModifier::DEFAULT_LIBRARY,
                        ],
                    },
                    full: Some(SemanticTokensFullOptions::Bool(true)),
                    range: Some(false),
                    work_done_progress_options: WorkDoneProgressOptions::default(),
                }
            )
        ),
        
        // Folding range support
        folding_range_provider: Some(FoldingRangeProviderCapability::Simple(true)),
        
        ..Default::default()
    }
}