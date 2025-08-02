// src/ast.rs

use crate::token::{Token, LiteralValue};

// The Visitor trait for our expression AST.
// It uses a generic type `T` for the return value of the visit methods.
pub trait Visitor<T> {
    fn visit_binary_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<T, crate::error::ParseError>;
    fn visit_grouping_expr(&mut self, expression: &Expr) -> Result<T, crate::error::ParseError>;
    fn visit_literal_expr(&mut self, value: &LiteralValue) -> Result<T, crate::error::ParseError>;
    fn visit_unary_expr(&mut self, operator: &Token, right: &Expr) -> Result<T, crate::error::ParseError>;
}

// The core Expression enum.
#[derive(Debug)]
pub enum Expr {
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Grouping {
        expression: Box<Expr>,
    },
    Literal {
        value: LiteralValue,
    },
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
}

impl Expr {
    // Each expression variant accepts a visitor.
    pub fn accept<T>(&self, visitor: &mut impl Visitor<T>) -> Result<T, crate::error::ParseError> {
        match self {
            Expr::Binary { left, operator, right } => visitor.visit_binary_expr(left, operator, right),
            Expr::Grouping { expression } => visitor.visit_grouping_expr(expression),
            Expr::Literal { value } => visitor.visit_literal_expr(value),
            Expr::Unary { operator, right } => visitor.visit_unary_expr(operator, right),
        }
    }
}