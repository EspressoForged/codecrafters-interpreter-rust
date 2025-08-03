use crate::ast::{Expr, Visitor as ExprVisitor};
use crate::interpreter::Interpreter;
use crate::parser::Parser;
use crate::resolver::Resolver;
use crate::scanner::Scanner;
use crate::token::{LiteralValue, Token};
use std::convert::Infallible;

mod ast;
mod environment;
mod error;
mod interpreter;
mod parser;
mod resolver;
mod scanner;
mod token;
mod value;

pub struct Runner {
    had_error: bool,
    had_runtime_error: bool,
}

impl Default for Runner {
    fn default() -> Self {
        Self::new()
    }
}

struct AstPrinter;

impl ExprVisitor<Result<String, Infallible>> for AstPrinter {
    fn visit_assign_expr(
        &mut self,
        _expr: &Expr,
        name: &Token,
        value: &Expr,
    ) -> Result<String, Infallible> {
        Ok(format!("(= {} {})", name.lexeme, self.evaluate(value)))
    }
    fn visit_binary_expr(
        &mut self,
        _expr: &Expr,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<String, Infallible> {
        Ok(format!(
            "({} {} {})",
            operator.lexeme,
            self.evaluate(left),
            self.evaluate(right)
        ))
    }
    fn visit_call_expr(
        &mut self,
        _expr: &Expr,
        callee: &Expr,
        _paren: &Token,
        arguments: &[Expr],
    ) -> Result<String, Infallible> {
        let mut builder = format!("(call {}", self.evaluate(callee));
        for arg in arguments {
            builder.push_str(&format!(" {}", self.evaluate(arg)));
        }
        builder.push(')');
        Ok(builder)
    }
    fn visit_get_expr(
        &mut self,
        _expr: &Expr,
        object: &Expr,
        name: &Token,
    ) -> Result<String, Infallible> {
        Ok(format!("(. {} {})", self.evaluate(object), name.lexeme))
    }
    fn visit_grouping_expr(
        &mut self,
        _expr: &Expr,
        expression: &Expr,
    ) -> Result<String, Infallible> {
        Ok(format!("(group {})", self.evaluate(expression)))
    }
    fn visit_literal_expr(
        &mut self,
        _expr: &Expr,
        value: &LiteralValue,
    ) -> Result<String, Infallible> {
        Ok(match value {
            LiteralValue::Null => "nil".to_string(),
            LiteralValue::String(s) => s.clone(),
            _ => value.to_string(),
        })
    }
    fn visit_logical_expr(
        &mut self,
        _expr: &Expr,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<String, Infallible> {
        Ok(format!(
            "({} {} {})",
            operator.lexeme,
            self.evaluate(left),
            self.evaluate(right)
        ))
    }
    fn visit_set_expr(
        &mut self,
        _expr: &Expr,
        object: &Expr,
        name: &Token,
        value: &Expr,
    ) -> Result<String, Infallible> {
        Ok(format!(
            "(= (. {} {}) {})",
            self.evaluate(object),
            name.lexeme,
            self.evaluate(value)
        ))
    }
    fn visit_super_expr(
        &mut self,
        _expr: &Expr,
        _keyword: &Token,
        method: &Token,
    ) -> Result<String, Infallible> {
        Ok(format!("(super {})", method.lexeme))
    }
    fn visit_this_expr(&mut self, _expr: &Expr, _keyword: &Token) -> Result<String, Infallible> {
        Ok("this".to_string())
    }
    fn visit_unary_expr(
        &mut self,
        _expr: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<String, Infallible> {
        Ok(format!("({} {})", operator.lexeme, self.evaluate(right)))
    }
    fn visit_variable_expr(&mut self, _expr: &Expr, name: &Token) -> Result<String, Infallible> {
        Ok(name.lexeme.clone())
    }
}

impl AstPrinter {
    fn evaluate(&mut self, expr: &Expr) -> String {
        expr.accept(self).unwrap()
    }
}

impl Runner {
    pub fn new() -> Self {
        Self {
            had_error: false,
            had_runtime_error: false,
        }
    }

    pub fn run_tokenize(&mut self, source: &str) {
        let scanner = Scanner::new(source);
        let (tokens, errors) = scanner.scan_tokens();

        if !errors.is_empty() {
            self.had_error = true;
            for err in errors {
                eprintln!("{err}");
            }
        }

        for token in tokens {
            println!("{token}");
        }
    }

    pub fn run_parse(&mut self, source: &str) {
        let scanner = Scanner::new(source);
        let (tokens, scan_errors) = scanner.scan_tokens();

        if !scan_errors.is_empty() {
            self.had_error = true;
            for err in scan_errors {
                eprintln!("{err}");
            }
            return;
        }

        let mut parser = Parser::new(tokens);
        let expression = match parser.parse_expression() {
            Ok(expr) => expr,
            Err(parse_error) => {
                self.had_error = true;
                eprintln!("{parse_error}");
                return;
            }
        };

        if self.had_error {
            return;
        }

        let mut printer = AstPrinter;
        match expression.accept(&mut printer) {
            Ok(s_expression) => println!("{s_expression}"),
            Err(_) => {
                self.had_error = true;
                eprintln!("Internal Error: AST printing failed.");
            }
        }
    }

    pub fn run_evaluate(&mut self, source: &str) {
        let scanner = Scanner::new(source);
        let (tokens, scan_errors) = scanner.scan_tokens();

        if !scan_errors.is_empty() {
            self.had_error = true;
            for err in scan_errors {
                eprintln!("{err}");
            }
            return;
        }

        let mut parser = Parser::new(tokens);
        let expression = match parser.parse_expression() {
            Ok(expr) => expr,
            Err(parse_error) => {
                self.had_error = true;
                eprintln!("{parse_error}");
                return;
            }
        };

        if self.had_error {
            return;
        }

        let mut interpreter = Interpreter::new();
        match interpreter.evaluate_single_expression(&expression) {
            Ok(value) => {
                println!("{value}");
            }
            Err(runtime_error) => {
                self.had_runtime_error = true;
                eprintln!("{runtime_error}");
            }
        }
    }

    pub fn run_file(&mut self, source: &str) {
        let scanner = Scanner::new(source);
        let (tokens, scan_errors) = scanner.scan_tokens();

        if !scan_errors.is_empty() {
            self.had_error = true;
            for err in scan_errors {
                eprintln!("{err}");
            }
            return;
        }

        let mut parser = Parser::new(tokens);
        let statements = match parser.parse_statements() {
            Ok(stmts) => stmts,
            Err(err) => {
                self.had_error = true;
                eprintln!("{err}");
                return;
            }
        };

        if self.had_error {
            return;
        }

        let mut interpreter = Interpreter::new();
        let resolver = Resolver::new(&mut interpreter);

        match resolver.resolve_stmts(&statements) {
            Ok(()) => (),
            Err(resolve_errors) => {
                self.had_error = true;
                for err in resolve_errors {
                    eprintln!("{err}");
                }
                return;
            }
        }

        if self.had_error {
            return;
        }

        if let Err(err) = interpreter.interpret(&statements) {
            self.had_runtime_error = true;
            eprintln!("{err}");
        }
    }

    pub fn had_error(&self) -> bool {
        self.had_error
    }

    pub fn had_runtime_error(&self) -> bool {
        self.had_runtime_error
    }
}
