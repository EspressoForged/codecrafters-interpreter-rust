use crate::token::Token;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LexicalError {
    #[error("[line {line}] Error: Unexpected character: {character}")]
    UnexpectedCharacter { line: usize, character: char },
    #[error("[line {line}] Error: Unterminated string.")]
    UnterminatedString { line: usize },
}

#[derive(Debug, Error)]
#[error("[line {line}] Error at '{lexeme}': {message}")]
pub struct ParseError {
    pub line: usize,
    pub lexeme: String,
    pub message: String,
}

impl ParseError {
    pub fn new(token: &Token, message: &str) -> Self {
        let lexeme = if token.token_type == crate::token::TokenType::Eof {
            "end".to_string()
        } else {
            token.lexeme.clone()
        };
        ParseError {
            line: token.line,
            lexeme,
            message: message.to_string(),
        }
    }
}

#[derive(Debug, Error)]
#[error("[line {line}] Error at '{lexeme}': {message}")]
pub struct ResolveError {
    pub line: usize,
    pub lexeme: String,
    pub message: String,
}

impl ResolveError {
    pub fn new(token: &Token, message: &str) -> Self {
        let lexeme = if token.token_type == crate::token::TokenType::Eof {
            "end".to_string()
        } else {
            token.lexeme.clone()
        };
        ResolveError {
            line: token.line,
            lexeme,
            message: message.to_string(),
        }
    }
}

#[derive(Debug, Error)]
#[error("{message}\n[line {line}]")]
pub struct RuntimeError {
    pub message: String,
    pub line: usize,
}

impl RuntimeError {
    pub fn new(token: &Token, message: &str) -> Self {
        RuntimeError {
            message: message.to_string(),
            line: token.line,
        }
    }
}
