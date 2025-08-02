// src/lib.rs

mod error;
mod scanner;
mod token;
mod ast;
mod parser;

use ast::{Expr, Visitor};
use token::{LiteralValue, Token};

// For now, the Runner just orchestrates scanning.
// It will grow as we add more stages.
pub struct Runner {
    had_error: bool,
    // No had_runtime_error needed yet
}

impl Runner {
    pub fn new() -> Self {
        Self { had_error: false }
    }

    pub fn run_tokenize(&mut self, source: &str) {
        let scanner = scanner::Scanner::new(source);
        let (tokens, errors) = scanner.scan_tokens();

        if !errors.is_empty() {
            self.had_error = true;
            for err in errors {
                eprintln!("{}", err);
            }
        }
        
        // Note: The prompt requires printing valid tokens even if errors occurred.
        for token in tokens {
            println!("{}", token);
        }
    }

    // Getter for main.rs to check for exit codes
    pub fn had_error(&self) -> bool {
        self.had_error
    }
    
    // This can be a no-op for now
    pub fn had_runtime_error(&self) -> bool {
        false
    }

    // Stubs for commands we aren't implementing yet
    pub fn run_parse(&mut self, source: &str) {
        let scanner = scanner::Scanner::new(source);
        let (tokens, errors) = scanner.scan_tokens();

        if !errors.is_empty() {
            self.had_error = true;
            for err in errors {
                eprintln!("{}", err);
            }
            return; // Don't try to parse if there were scan errors.
        }

        let mut parser = parser::Parser::new(tokens);
        match parser.parse() {
            Ok(expression) => {
                // On success, print the AST.
                let mut printer = AstPrinter;
                match expression.accept(&mut printer) {
                    Ok(s_expr) => println!("{}", s_expr),
                    Err(e) => { // Should not happen with AstPrinter, but good practice
                        self.had_error = true;
                        eprintln!("{}", e);
                    }
                }
            }
            Err(err) => {
                // On failure, report the parse error.
                self.had_error = true;
                eprintln!("{}", err);
            }
        }
    }

    pub fn run_evaluate(&mut self, _source: &str) { panic!("Evaluation not implemented"); }
    pub fn run_file(&mut self, _source: &str) { panic!("Running not implemented"); }
}

struct AstPrinter;

impl Visitor<String> for AstPrinter {
    // The visit methods recursively build the S-expression string.
    fn visit_binary_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<String, error::ParseError> {
        Ok(format!("({} {} {})", operator.lexeme, left.accept(self)?, right.accept(self)?))
    }

    fn visit_grouping_expr(&mut self, expression: &Expr) -> Result<String, error::ParseError> {
        Ok(format!("(group {})", expression.accept(self)?))
    }

    fn visit_literal_expr(&mut self, value: &LiteralValue) -> Result<String, error::ParseError> {
        Ok(match value {
            // Special case for Nil to print "nil" for the AST
            LiteralValue::Null => "nil".to_string(), 
            // Strings in the AST output don't have quotes
            LiteralValue::String(s) => s.clone(),
            // All other literals can use their default Display impl
            _ => value.to_string(),
        })
    }
    
    fn visit_unary_expr(&mut self, operator: &Token, right: &Expr) -> Result<String, error::ParseError> {
        Ok(format!("({} {})", operator.lexeme, right.accept(self)?))
    }
}