//! Parser for EVM Assembly (geas syntax)
//! 
//! This module implements a recursive descent parser that converts tokens into an AST.

use evm_asm_ast::*;
use evm_asm_lexer::{Token, TokenKind, EvmAsmLexer};
use evm_asm_evm::{is_opcode, Fork};
use anyhow::{Result, bail};

/// Parser for EVM assembly
pub struct Parser {
    tokens: Vec<Token>,
    current: usize,
    /// Current target fork (defaults to latest)
    target_fork: Fork,
}

impl Parser {
    /// Create a new parser from source text
    pub fn new(source: &str) -> Self {
        let lexer = EvmAsmLexer::new(source);
        let tokens = lexer.collect_tokens();
        
        Self {
            tokens,
            current: 0,
            target_fork: Fork::Shanghai, // Default to Shanghai which includes SHR
        }
    }

    /// Parse the tokens into a program
    pub fn parse(mut self) -> Result<Program> {
        let mut statements = Vec::new();
        
        while !self.is_at_end() {
            // Skip newlines at the top level
            if self.match_token(&TokenKind::Newline) {
                continue;
            }
            
            match self.parse_statement() {
                Ok(stmt) => statements.push(stmt),
                Err(e) => bail!("Parse error at line {}: {}", self.current_line(), e),
            }
        }
        
        Ok(Program {
            statements,
            source_file: None,
        })
    }

    /// Parse a single statement
    fn parse_statement(&mut self) -> Result<Statement> {
        // Handle comments
        if let Some(comment) = self.match_comment() {
            return Ok(Statement::Comment(comment));
        }
        
        // Handle directives
        if self.check(&TokenKind::Define) {
            return self.parse_define();
        }
        
        if self.match_token(&TokenKind::Include) {
            return self.parse_include();
        }
        
        if self.match_token(&TokenKind::Assemble) {
            return self.parse_assemble();
        }
        
        if self.match_token(&TokenKind::Pragma) {
            return self.parse_pragma();
        }
        
        // Handle macro invocations (starting with %)
        if self.match_token(&TokenKind::Percent) || self.match_token(&TokenKind::Modulo) {
            return self.parse_macro_invocation();
        }
        
        // Handle labels
        if let Some(label) = self.try_parse_label() {
            return Ok(Statement::Label(label));
        }
        
        // Handle instructions
        if let Some(ident) = self.match_identifier() {
            // Check if it's an opcode
            if is_opcode(&ident) {
                return self.parse_instruction(ident);
            } else {
                bail!("Unknown instruction or identifier: {}", ident);
            }
        }
        
        bail!("Unexpected token: {:?}", self.peek())
    }

    /// Parse a #define directive
    fn parse_define(&mut self) -> Result<Statement> {
        let start_span = self.advance().span; // consume #define
        
        // Check if it's an instruction macro (starts with %)
        if self.match_token(&TokenKind::Percent) || self.match_token(&TokenKind::Modulo) {
            let name = self.consume_identifier("Expected macro name after %")?;
            let params = self.parse_parameter_list()?;
            
            self.consume(&TokenKind::LBrace, "Expected '{' after macro parameters")?;
            
            let mut body = Vec::new();
            while !self.check(&TokenKind::RBrace) && !self.is_at_end() {
                if self.match_token(&TokenKind::Newline) {
                    continue;
                }
                body.push(self.parse_statement()?);
            }
            
            let end_span = self.consume(&TokenKind::RBrace, "Expected '}' to close macro body")?.span;
            
            Ok(Statement::MacroDefinition(MacroDefinition::Instruction {
                name: format!("%{}", name),
                params,
                body,
                span: Span::new(start_span.start, end_span.end, start_span.line, start_span.column),
            }))
        } else {
            // Expression macro
            let name = self.consume_identifier("Expected macro name")?;
            let params = self.parse_parameter_list()?;
            
            self.consume(&TokenKind::Equals, "Expected '=' in expression macro")?;
            
            let expr = self.parse_expression()?;
            
            // Consume optional newline
            self.match_token(&TokenKind::Newline);
            
            Ok(Statement::MacroDefinition(MacroDefinition::Expression {
                name,
                params,
                body: expr,
                span: start_span,
            }))
        }
    }

    /// Parse a parameter list (x, y, z) or empty ()
    fn parse_parameter_list(&mut self) -> Result<Vec<String>> {
        let mut params = Vec::new();
        
        if self.match_token(&TokenKind::LParen) {
            while !self.check(&TokenKind::RParen) && !self.is_at_end() {
                params.push(self.consume_identifier("Expected parameter name")?);
                
                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
            
            self.consume(&TokenKind::RParen, "Expected ')' after parameters")?;
        }
        
        Ok(params)
    }

    /// Parse an include directive
    fn parse_include(&mut self) -> Result<Statement> {
        let path = self.consume_string("Expected file path after #include")?;
        self.match_token(&TokenKind::Newline);
        
        Ok(Statement::Include(Include {
            path,
            span: self.previous().span,
        }))
    }

    /// Parse an assemble directive
    fn parse_assemble(&mut self) -> Result<Statement> {
        let path = self.consume_string("Expected file path after #assemble")?;
        self.match_token(&TokenKind::Newline);
        
        Ok(Statement::Assemble(Assemble {
            path,
            span: self.previous().span,
        }))
    }

    /// Parse a pragma directive
    fn parse_pragma(&mut self) -> Result<Statement> {
        let pragma_type = self.consume_identifier("Expected pragma type")?;
        let value = self.consume_string("Expected pragma value")?;
        self.match_token(&TokenKind::Newline);
        
        // Update target fork if this is a target pragma
        if pragma_type == "target" {
            if let Some(fork) = Fork::from_str(&value) {
                self.target_fork = fork;
            }
        }
        
        Ok(Statement::Pragma(Pragma {
            pragma_type,
            value,
            span: self.previous().span,
        }))
    }

    /// Parse a macro invocation
    fn parse_macro_invocation(&mut self) -> Result<Statement> {
        let name = self.consume_identifier("Expected macro name after %")?;
        let mut args = Vec::new();
        
        if self.match_token(&TokenKind::LParen) {
            while !self.check(&TokenKind::RParen) && !self.is_at_end() {
                args.push(self.parse_expression()?);
                
                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
            
            self.consume(&TokenKind::RParen, "Expected ')' after macro arguments")?;
        }
        
        self.match_token(&TokenKind::Newline);
        
        Ok(Statement::MacroInvocation(MacroInvocation {
            name: format!("%{}", name),
            args,
            span: self.previous().span,
        }))
    }

    /// Try to parse a label
    fn try_parse_label(&mut self) -> Option<Label> {
        let checkpoint = self.current;
        
        // Check for dotted label
        let is_dotted = self.match_token(&TokenKind::Dot);
        
        if let Some(name) = self.match_identifier() {
            if self.match_token(&TokenKind::Colon) {
                self.match_token(&TokenKind::Newline);
                return Some(Label {
                    name: if is_dotted { format!(".{}", name) } else { name },
                    is_dotted,
                    span: self.previous().span,
                });
            }
        }
        
        // Restore position if not a label
        self.current = checkpoint;
        None
    }

    /// Parse an instruction
    fn parse_instruction(&mut self, opcode: String) -> Result<Statement> {
        let start_span = self.previous().span;
        
        // Check if this is a PUSH instruction that needs an argument
        let upper_opcode = opcode.to_uppercase();
        let needs_argument = upper_opcode.starts_with("PUSH");
        let may_have_argument = upper_opcode == "JUMP" || upper_opcode == "JUMPI";
        
        let argument = if needs_argument {
            if self.check(&TokenKind::Newline) || self.is_at_end() {
                // PUSH requires an argument
                bail!("Opcode '{}' requires an argument", opcode);
            }
            Some(self.parse_expression()?)
        } else if may_have_argument && !self.check(&TokenKind::Newline) && !self.is_at_end() {
            // JUMP/JUMPI can optionally have an argument
            Some(self.parse_expression()?)
        } else {
            None
        };
        
        self.match_token(&TokenKind::Newline);
        
        Ok(Statement::Instruction(Instruction {
            opcode: opcode.to_uppercase(),
            argument,
            span: start_span,
        }))
    }

    /// Parse an expression
    fn parse_expression(&mut self) -> Result<Expression> {
        self.parse_or()
    }

    /// Parse OR expression
    fn parse_or(&mut self) -> Result<Expression> {
        let mut expr = self.parse_xor()?;
        
        while self.match_token(&TokenKind::BitOr) {
            let right = self.parse_xor()?;
            expr = Expression::BinaryOp {
                left: Box::new(expr),
                op: BinaryOperator::BitOr,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    /// Parse XOR expression
    fn parse_xor(&mut self) -> Result<Expression> {
        let mut expr = self.parse_and()?;
        
        while self.match_token(&TokenKind::BitXor) {
            let right = self.parse_and()?;
            expr = Expression::BinaryOp {
                left: Box::new(expr),
                op: BinaryOperator::BitXor,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    /// Parse AND expression
    fn parse_and(&mut self) -> Result<Expression> {
        let mut expr = self.parse_shift()?;
        
        while self.match_token(&TokenKind::BitAnd) {
            let right = self.parse_shift()?;
            expr = Expression::BinaryOp {
                left: Box::new(expr),
                op: BinaryOperator::BitAnd,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    /// Parse shift expression
    fn parse_shift(&mut self) -> Result<Expression> {
        let mut expr = self.parse_additive()?;
        
        while let Some(op) = self.match_shift_op() {
            let right = self.parse_additive()?;
            expr = Expression::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    /// Parse additive expression
    fn parse_additive(&mut self) -> Result<Expression> {
        let mut expr = self.parse_multiplicative()?;
        
        while let Some(op) = self.match_additive_op() {
            let right = self.parse_multiplicative()?;
            expr = Expression::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    /// Parse multiplicative expression
    fn parse_multiplicative(&mut self) -> Result<Expression> {
        let mut expr = self.parse_unary()?;
        
        while let Some(op) = self.match_multiplicative_op() {
            let right = self.parse_unary()?;
            expr = Expression::BinaryOp {
                left: Box::new(expr),
                op,
                right: Box::new(right),
            };
        }
        
        Ok(expr)
    }

    /// Parse unary expression
    fn parse_unary(&mut self) -> Result<Expression> {
        // Handle unary minus for negative numbers
        if self.match_token(&TokenKind::Minus) {
            let expr = self.parse_unary()?;
            // For simplicity, create a binary expression 0 - expr
            return Ok(Expression::BinaryOp {
                left: Box::new(Expression::Number("0".to_string())),
                op: BinaryOperator::Sub,
                right: Box::new(expr),
            });
        }
        
        // Handle label references
        if self.match_token(&TokenKind::At) {
            // Check for dotted label reference @.label
            if self.match_token(&TokenKind::Dot) {
                let name = self.consume_identifier("Expected label name after @.")?;
                return Ok(Expression::LabelRef(format!(".{}", name)));
            } else {
                let name = self.consume_identifier("Expected label name after @")?;
                return Ok(Expression::LabelRef(name));
            }
        }
        
        // Handle parameter references
        if self.match_token(&TokenKind::Dollar) {
            let name = self.consume_identifier("Expected parameter name after $")?;
            return Ok(Expression::ParamRef(name));
        }
        
        self.parse_primary()
    }

    /// Parse primary expression
    fn parse_primary(&mut self) -> Result<Expression> {
        // Numbers
        if let Some(num) = self.match_number() {
            return Ok(Expression::Number(num));
        }
        
        // Strings
        if let Some(s) = self.match_string() {
            return Ok(Expression::String(s));
        }
        
        // Parenthesized expression
        if self.match_token(&TokenKind::LParen) {
            let expr = self.parse_expression()?;
            self.consume(&TokenKind::RParen, "Expected ')' after expression")?;
            return Ok(expr);
        }
        
        // Builtin functions (start with .)
        if self.match_token(&TokenKind::Dot) {
            let name = self.consume_identifier("Expected builtin function name after '.'")?;
            let full_name = format!(".{}", name);
            
            // Builtin functions always have parentheses
            self.consume(&TokenKind::LParen, "Expected '(' after builtin function")?;
            
            let mut args = Vec::new();
            while !self.check(&TokenKind::RParen) && !self.is_at_end() {
                args.push(self.parse_expression()?);
                
                if !self.match_token(&TokenKind::Comma) {
                    break;
                }
            }
            
            self.consume(&TokenKind::RParen, "Expected ')' after function arguments")?;
            
            return Ok(Expression::FunctionCall { name: full_name, args });
        }
        
        // Identifiers (macros or regular functions)
        if let Some(name) = self.match_identifier() {
            // Check if it's a function call
            if self.match_token(&TokenKind::LParen) {
                let mut args = Vec::new();
                
                while !self.check(&TokenKind::RParen) && !self.is_at_end() {
                    args.push(self.parse_expression()?);
                    
                    if !self.match_token(&TokenKind::Comma) {
                        break;
                    }
                }
                
                self.consume(&TokenKind::RParen, "Expected ')' after function arguments")?;
                
                return Ok(Expression::FunctionCall { name, args });
            } else {
                return Ok(Expression::Identifier(name));
            }
        }
        
        bail!("Expected expression, got {:?}", self.peek())
    }

    // Helper methods

    fn match_shift_op(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenKind::Shl) {
            Some(BinaryOperator::Shl)
        } else if self.match_token(&TokenKind::Shr) {
            Some(BinaryOperator::Shr)
        } else {
            None
        }
    }

    fn match_additive_op(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenKind::Plus) {
            Some(BinaryOperator::Add)
        } else if self.match_token(&TokenKind::Minus) {
            Some(BinaryOperator::Sub)
        } else {
            None
        }
    }

    fn match_multiplicative_op(&mut self) -> Option<BinaryOperator> {
        if self.match_token(&TokenKind::Star) {
            Some(BinaryOperator::Mul)
        } else if self.match_token(&TokenKind::Slash) {
            Some(BinaryOperator::Div)
        } else if self.match_token(&TokenKind::Modulo) {
            Some(BinaryOperator::Mod)
        } else {
            None
        }
    }

    fn match_comment(&mut self) -> Option<String> {
        if let Some(token) = self.peek() {
            if let TokenKind::Comment(text) = &token.kind {
                let comment = text.clone();
                self.advance();
                self.match_token(&TokenKind::Newline);
                return Some(comment);
            }
        }
        None
    }

    fn match_identifier(&mut self) -> Option<String> {
        if let Some(token) = self.peek() {
            if let TokenKind::Identifier(name) = &token.kind {
                let ident = name.clone();
                self.advance();
                return Some(ident);
            }
        }
        None
    }

    fn match_number(&mut self) -> Option<String> {
        if let Some(token) = self.peek() {
            if let TokenKind::Number(num) = &token.kind {
                let number = num.clone();
                self.advance();
                return Some(number);
            }
        }
        None
    }

    fn match_string(&mut self) -> Option<String> {
        if let Some(token) = self.peek() {
            if let TokenKind::String(s) = &token.kind {
                let string = s.clone();
                self.advance();
                return Some(string);
            }
        }
        None
    }

    fn consume_identifier(&mut self, message: &str) -> Result<String> {
        if let Some(ident) = self.match_identifier() {
            Ok(ident)
        } else {
            bail!("{}", message)
        }
    }

    fn consume_string(&mut self, message: &str) -> Result<String> {
        if let Some(s) = self.match_string() {
            Ok(s)
        } else {
            bail!("{}", message)
        }
    }

    fn match_token(&mut self, kind: &TokenKind) -> bool {
        if self.check(kind) {
            self.advance();
            true
        } else {
            false
        }
    }

    fn check(&self, kind: &TokenKind) -> bool {
        if let Some(token) = self.peek() {
            std::mem::discriminant(&token.kind) == std::mem::discriminant(kind)
        } else {
            false
        }
    }

    fn consume(&mut self, kind: &TokenKind, message: &str) -> Result<&Token> {
        if self.check(kind) {
            Ok(self.advance())
        } else {
            bail!("{}", message)
        }
    }

    fn advance(&mut self) -> &Token {
        if !self.is_at_end() {
            self.current += 1;
        }
        self.previous()
    }

    fn is_at_end(&self) -> bool {
        self.current >= self.tokens.len()
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.current)
    }

    fn previous(&self) -> &Token {
        &self.tokens[self.current - 1]
    }

    fn current_line(&self) -> usize {
        if let Some(token) = self.peek() {
            token.span.line
        } else if self.current > 0 {
            self.previous().span.line
        } else {
            1
        }
    }
}

#[cfg(test)]
mod test_files;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_simple_instructions() {
        let source = "push 1\nadd\nstop";
        let parser = Parser::new(source);
        let program = parser.parse().unwrap();
        
        assert_eq!(program.statements.len(), 3);
        
        match &program.statements[0] {
            Statement::Instruction(inst) => {
                assert_eq!(inst.opcode, "PUSH");
                assert!(inst.argument.is_some());
            }
            _ => panic!("Expected instruction"),
        }
    }

    #[test]
    fn test_parse_labels() {
        let source = "start:\n  push 1\n.end:";
        let parser = Parser::new(source);
        let program = parser.parse().unwrap();
        
        assert_eq!(program.statements.len(), 3);
        
        match &program.statements[0] {
            Statement::Label(label) => {
                assert_eq!(label.name, "start");
                assert!(!label.is_dotted);
            }
            _ => panic!("Expected label"),
        }
        
        match &program.statements[2] {
            Statement::Label(label) => {
                assert_eq!(label.name, ".end");
                assert!(label.is_dotted);
            }
            _ => panic!("Expected dotted label"),
        }
    }

    #[test]
    fn test_parse_macro_definition() {
        let source = "#define FOO = 42\n#define %bar(x) { push $x }";
        let parser = Parser::new(source);
        let program = parser.parse().unwrap();
        
        assert_eq!(program.statements.len(), 2);
        
        match &program.statements[0] {
            Statement::MacroDefinition(MacroDefinition::Expression { name, .. }) => {
                assert_eq!(name, "FOO");
            }
            _ => panic!("Expected expression macro"),
        }
        
        match &program.statements[1] {
            Statement::MacroDefinition(MacroDefinition::Instruction { name, params, .. }) => {
                assert_eq!(name, "%bar");
                assert_eq!(params.len(), 1);
                assert_eq!(params[0], "x");
            }
            _ => panic!("Expected instruction macro"),
        }
    }
}