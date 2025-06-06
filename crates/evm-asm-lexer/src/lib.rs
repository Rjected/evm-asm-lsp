//! Lexer for EVM Assembly (geas syntax)
//! 
//! This module provides tokenization for geas assembly files using the logos crate.

use logos::{Logos, Lexer};
use evm_asm_ast::Span;

/// Token types for EVM assembly
#[derive(Logos, Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Comments
    #[regex(r";[^\n]*", |lex| lex.slice()[1..].trim().to_string())]
    Comment(String),

    // Directives
    #[token("#define")]
    Define,
    
    #[token("#include")]
    Include,
    
    #[token("#assemble")]
    Assemble,
    
    #[token("#pragma")]
    Pragma,

    // Keywords and special tokens
    #[token("@")]
    At,
    
    #[token("$")]
    Dollar,
    
    #[token("%", priority = 1)]
    Percent,
    
    #[token(":")]
    Colon,
    
    #[token("=")]
    Equals,
    
    #[token("{")]
    LBrace,
    
    #[token("}")]
    RBrace,
    
    #[token("(")]
    LParen,
    
    #[token(")")]
    RParen,
    
    #[token(",")]
    Comma,
    
    #[token(".")]
    Dot,

    // Binary operators
    #[token("+")]
    Plus,
    
    #[token("-")]
    Minus,
    
    #[token("*")]
    Star,
    
    #[token("/")]
    Slash,
    
    #[token("%", priority = 2)] // Higher priority than Percent token
    Modulo,
    
    #[token("<<")]
    Shl,
    
    #[token(">>")]
    Shr,
    
    #[token("&")]
    BitAnd,
    
    #[token("|")]
    BitOr,
    
    #[token("^")]
    BitXor,

    // String literals
    #[regex(r#""([^"\\]|\\.)*""#, |lex| lex.slice()[1..lex.slice().len()-1].to_string())]
    String(String),

    // Numbers (decimal, hex, binary)
    #[regex(r"0[xX][0-9a-fA-F]+", |lex| lex.slice().to_string())]
    #[regex(r"0[bB][01]+", |lex| lex.slice().to_string())]
    #[regex(r"[0-9]+", |lex| lex.slice().to_string())]
    Number(String),

    // Identifiers (including opcodes)
    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    // Whitespace and newlines
    #[regex(r"[ \t]+", logos::skip)]
    #[regex(r"\r?\n")]
    Newline,

    // Error token is implicit in logos 0.13+
}

/// Token with position information
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// Lexer wrapper that produces tokens with position information
pub struct EvmAsmLexer<'source> {
    inner: Lexer<'source, TokenKind>,
    line: usize,
    column: usize,
    last_pos: usize,
}

impl<'source> EvmAsmLexer<'source> {
    /// Create a new lexer for the given source
    pub fn new(source: &'source str) -> Self {
        Self {
            inner: TokenKind::lexer(source),
            line: 1,
            column: 1,
            last_pos: 0,
        }
    }

    /// Get the next token
    pub fn next_token(&mut self) -> Option<Token> {
        let kind = self.inner.next()?.ok()?;
        let span_range = self.inner.span();
        
        // Update position tracking
        let source = self.inner.source();
        for ch in source[self.last_pos..span_range.start].chars() {
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
        
        let span = Span::new(
            span_range.start,
            span_range.end,
            self.line,
            self.column,
        );
        
        // Update column for the token itself
        let token_text = &source[span_range.start..span_range.end];
        for ch in token_text.chars() {
            if ch == '\n' {
                self.line += 1;
                self.column = 1;
            } else {
                self.column += 1;
            }
        }
        
        self.last_pos = span_range.end;
        
        Some(Token { kind, span })
    }

    /// Collect all tokens into a vector
    pub fn collect_tokens(mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(token) = self.next_token() {
            tokens.push(token);
        }
        tokens
    }
}

/// Helper function to check if a string is an EVM opcode
pub fn is_opcode(s: &str) -> bool {
    // This is a simplified check - in reality, we'd have a complete list
    // For now, we'll check common patterns
    let upper = s.to_uppercase();
    
    // Common opcode patterns
    matches!(upper.as_str(),
        // Stack operations
        "PUSH" | "PUSH0" | "PUSH1" | "PUSH2" | "PUSH3" | "PUSH4" | "PUSH5" | 
        "PUSH6" | "PUSH7" | "PUSH8" | "PUSH9" | "PUSH10" | "PUSH11" | "PUSH12" |
        "PUSH13" | "PUSH14" | "PUSH15" | "PUSH16" | "PUSH17" | "PUSH18" | "PUSH19" |
        "PUSH20" | "PUSH21" | "PUSH22" | "PUSH23" | "PUSH24" | "PUSH25" | "PUSH26" |
        "PUSH27" | "PUSH28" | "PUSH29" | "PUSH30" | "PUSH31" | "PUSH32" |
        "POP" | "DUP1" | "DUP2" | "DUP3" | "DUP4" | "DUP5" | "DUP6" | "DUP7" |
        "DUP8" | "DUP9" | "DUP10" | "DUP11" | "DUP12" | "DUP13" | "DUP14" |
        "DUP15" | "DUP16" | "SWAP1" | "SWAP2" | "SWAP3" | "SWAP4" | "SWAP5" |
        "SWAP6" | "SWAP7" | "SWAP8" | "SWAP9" | "SWAP10" | "SWAP11" | "SWAP12" |
        "SWAP13" | "SWAP14" | "SWAP15" | "SWAP16" |
        
        // Arithmetic
        "ADD" | "SUB" | "MUL" | "DIV" | "SDIV" | "MOD" | "SMOD" | "ADDMOD" |
        "MULMOD" | "EXP" | "SIGNEXTEND" |
        
        // Comparison & Logic
        "LT" | "GT" | "SLT" | "SGT" | "EQ" | "ISZERO" | "AND" | "OR" | "XOR" |
        "NOT" | "BYTE" | "SHL" | "SHR" | "SAR" |
        
        // Memory & Storage
        "MLOAD" | "MSTORE" | "MSTORE8" | "SLOAD" | "SSTORE" | "MCOPY" | "TLOAD" | "TSTORE" |
        
        // Flow control
        "JUMP" | "JUMPI" | "PC" | "MSIZE" | "GAS" | "JUMPDEST" |
        
        // Block & Transaction
        "BLOCKHASH" | "COINBASE" | "TIMESTAMP" | "NUMBER" | "DIFFICULTY" | 
        "PREVRANDAO" | "GASLIMIT" | "CHAINID" | "SELFBALANCE" | "BASEFEE" |
        "BLOBHASH" | "BLOBBASEFEE" |
        
        // Account
        "BALANCE" | "ORIGIN" | "CALLER" | "CALLVALUE" | "CALLDATALOAD" |
        "CALLDATASIZE" | "CALLDATACOPY" | "CODESIZE" | "CODECOPY" | "GASPRICE" |
        "EXTCODESIZE" | "EXTCODECOPY" | "RETURNDATASIZE" | "RETURNDATACOPY" |
        "EXTCODEHASH" |
        
        // Environmental
        "CREATE" | "CALL" | "CALLCODE" | "RETURN" | "DELEGATECALL" | "CREATE2" |
        "STATICCALL" | "REVERT" | "INVALID" | "SELFDESTRUCT" | "SENDALL" |
        
        // System
        "STOP" | "LOG0" | "LOG1" | "LOG2" | "LOG3" | "LOG4" |
        
        // Keccak
        "SHA3" | "KECCAK256"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_simple_tokens() {
        let source = "push 1 add";
        let lexer = EvmAsmLexer::new(source);
        
        let tokens = lexer.collect_tokens();
        assert_eq!(tokens.len(), 3);
        
        match &tokens[0].kind {
            TokenKind::Identifier(s) => assert_eq!(s, "push"),
            _ => panic!("Expected identifier"),
        }
        
        match &tokens[1].kind {
            TokenKind::Number(n) => assert_eq!(n, "1"),
            _ => panic!("Expected number"),
        }
        
        match &tokens[2].kind {
            TokenKind::Identifier(s) => assert_eq!(s, "add"),
            _ => panic!("Expected identifier"),
        }
    }

    #[test]
    fn test_comments() {
        let source = "; This is a comment\npush 1";
        let lexer = EvmAsmLexer::new(source);
        
        let tokens = lexer.collect_tokens();
        assert_eq!(tokens.len(), 4); // comment, newline, push, 1
        
        match &tokens[0].kind {
            TokenKind::Comment(c) => assert_eq!(c, "This is a comment"),
            _ => panic!("Expected comment"),
        }
    }

    #[test]
    fn test_labels() {
        let source = "label:\n.dotted:";
        let lexer = EvmAsmLexer::new(source);
        
        let tokens = lexer.collect_tokens();
        
        // Should have: label, :, newline, ., dotted, :
        assert_eq!(tokens.len(), 6);
    }

    #[test]
    fn test_macro_definition() {
        let source = "#define %mymacro { push 1 }";
        let lexer = EvmAsmLexer::new(source);
        
        let tokens = lexer.collect_tokens();
        
        assert!(matches!(tokens[0].kind, TokenKind::Define));
        // The % is being lexed as Modulo due to higher priority
        assert!(matches!(tokens[1].kind, TokenKind::Modulo));
        assert!(matches!(&tokens[2].kind, TokenKind::Identifier(s) if s == "mymacro"));
        assert!(matches!(tokens[3].kind, TokenKind::LBrace));
    }
}