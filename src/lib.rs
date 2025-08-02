// src/lib.rs

mod ast;
mod environment;
mod error;
mod interpreter;
mod parser;
mod scanner;
mod token;
mod value;

use ast::{Expr, Visitor};
use token::{LiteralValue, Token};

use crate::error::RuntimeError;

// For now, the Runner just orchestrates scanning.
// It will grow as we add more stages.
pub struct Runner {
    had_error: bool,
    had_runtime_error: bool,
}

impl Runner {
    pub fn new() -> Self {
        Self {
            had_error: false,
            had_runtime_error: false,
        }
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
        self.had_runtime_error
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
        match parser.parse_expression() {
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

    pub fn run_evaluate(&mut self, source: &str) {
        // Stage 1: Scan
        let scanner = crate::scanner::Scanner::new(source);
        let (tokens, scan_errors) = scanner.scan_tokens();

        // Handle scanning errors.
        if !scan_errors.is_empty() {
            self.had_error = true;
            for err in scan_errors {
                eprintln!("{}", err);
            }
            // Don't proceed to parsing if the token stream is unreliable.
            return;
        }

        // Stage 2: Parse
        let mut parser = crate::parser::Parser::new(tokens);
        let expression = match parser.parse_expression() {
            Ok(expr) => expr,
            Err(parse_error) => {
                self.had_error = true;
                eprintln!("{}", parse_error);
                return;
            }
        };

        // A safety check. If the parser reported an error (which it does via Err),
        // we should have returned. But this makes it explicit that we don't
        // interpret code that has static errors.
        if self.had_error {
            return;
        }

        // Stage 3: Interpret
        let mut interpreter = crate::interpreter::Interpreter::new();
        match interpreter.evaluate_single_expression(&expression) {
            Ok(value) => {
                // On successful interpretation, print the final value to stdout.
                println!("{}", value);
            }
            Err(runtime_error) => {
                // On a runtime error, set the specific flag and report to stderr.
                self.had_runtime_error = true;
                eprintln!("{}", runtime_error);
            }
        }
    }    

    pub fn run_file(&mut self, source: &str) {
        let scanner = scanner::Scanner::new(source);
        let (tokens, scan_errors) = scanner.scan_tokens();

        if !scan_errors.is_empty() {
            self.had_error = true;
            for err in scan_errors {
                eprintln!("{}", err);
            }
            return;
        }

        let mut parser = parser::Parser::new(tokens);
        let statements = match parser.parse_statements() {
            Ok(stmts) => stmts,
            Err(err) => {
                self.had_error = true;
                eprintln!("{}", err);
                return;
            }
        };

        if self.had_error { return; }

        // Create the interpreter and run the statements.
        let mut interpreter = interpreter::Interpreter::new();
        if let Err(err) = interpreter.interpret(&statements) {
            self.had_runtime_error = true;
            eprintln!("{}", err);
        }
    }
}

struct AstPrinter;

impl Visitor<String> for AstPrinter {
    // The visit methods recursively build the S-expression string.

    fn visit_assign_expr(&mut self, name: &Token, value: &Expr) -> Result<String, RuntimeError> {
        Ok(format!("(= {} {})", name.lexeme, value.accept(self)?))
    }

    fn visit_binary_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<String, RuntimeError> {
        Ok(format!("({} {} {})", operator.lexeme, left.accept(self)?, right.accept(self)?))
    }

    fn visit_grouping_expr(&mut self, expression: &Expr) -> Result<String, RuntimeError> {
        Ok(format!("(group {})", expression.accept(self)?))
    }

    fn visit_literal_expr(&mut self, value: &LiteralValue) -> Result<String, RuntimeError> {
        Ok(match value {
            // Special case for Nil to print "nil" for the AST
            LiteralValue::Null => "nil".to_string(), 
            // Strings in the AST output don't have quotes
            LiteralValue::String(s) => s.clone(),
            // All other literals can use their default Display impl
            _ => value.to_string(),
        })
    }

    fn visit_logical_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<String, RuntimeError> {
        Ok(format!("({} {} {})", operator.lexeme, left.accept(self)?, right.accept(self)?))
    }    

    fn visit_unary_expr(&mut self, operator: &Token, right: &Expr) -> Result<String, RuntimeError> {
        Ok(format!("({} {})", operator.lexeme, right.accept(self)?))
    }

    fn visit_variable_expr(&mut self, name: &Token) -> Result<String, RuntimeError> {
        Ok(name.lexeme.clone())
    }    
}