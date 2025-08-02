// src/error.rs
use thiserror::Error;

#[derive(Debug, Error)]
pub enum LexicalError {
    #[error("[line {line}] Error: Unexpected character: {character}")]
    UnexpectedCharacter { line: usize, character: char },
    
    #[error("[line {line}] Error: Unterminated string.")]
    UnterminatedString { line: usize },
}