// src/ast.rs

use crate::error::RuntimeError;
use crate::token::{Token, LiteralValue};

// The Visitor trait for our expression AST.
// It uses a generic type `T` for the return value of the visit methods.
pub trait Visitor<T> {
    fn visit_assign_expr(&mut self, name: &Token, value: &Expr) -> Result<T, RuntimeError>;
    fn visit_binary_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<T, RuntimeError>;
    fn visit_grouping_expr(&mut self, expression: &Expr) -> Result<T, RuntimeError>;
    fn visit_literal_expr(&mut self, value: &LiteralValue) -> Result<T, RuntimeError>;
    fn visit_logical_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<T, RuntimeError>;
    fn visit_unary_expr(&mut self, operator: &Token, right: &Expr) -> Result<T, RuntimeError>;
    fn visit_variable_expr(&mut self, name: &Token) -> Result<T, RuntimeError>;    
}

// The visitor trait for statements.
pub trait StmtVisitor<T> {
    fn visit_block_stmt(&mut self, statements: &[Stmt]) -> Result<T, RuntimeError>;
    fn visit_expression_stmt(&mut self, expression: &Expr) -> Result<T, RuntimeError>;
    fn visit_if_stmt(&mut self, condition: &Expr, then_branch: &Stmt, else_branch: &Option<Box<Stmt>>) -> Result<T, RuntimeError>; // NEW
    fn visit_print_stmt(&mut self, expression: &Expr) -> Result<T, RuntimeError>;
    fn visit_var_stmt(&mut self, name: &Token, initializer: &Option<Expr>) -> Result<T, RuntimeError>;
    fn visit_while_stmt(&mut self, condition: &Expr, body: &Stmt) -> Result<T, RuntimeError>;    
}

// The statement enum.
#[derive(Debug)]
pub enum Stmt {
    Block { statements: Vec<Stmt> },
    Expression(Expr),
    If {
        condition: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    Print(Expr),
    Var {
        name: Token,
        initializer: Option<Expr>,
    },
    While {
        condition: Expr,
        body: Box<Stmt>,
    },    
}

impl Stmt {
    pub fn accept<T>(&self, visitor: &mut impl StmtVisitor<T>) -> Result<T, RuntimeError> {
        match self {
            Stmt::Block { statements } => visitor.visit_block_stmt(statements),
            Stmt::Expression(expr) => visitor.visit_expression_stmt(expr),
            Stmt::If { condition, then_branch, else_branch } => {
                visitor.visit_if_stmt(condition, then_branch, else_branch)
            }
            Stmt::Print(expr) => visitor.visit_print_stmt(expr),
            Stmt::Var { name, initializer } => visitor.visit_var_stmt(name, initializer),
            Stmt::While { condition, body } => visitor.visit_while_stmt(condition, body),
        }
    }
}

// The core Expression enum.
#[derive(Debug)]
pub enum Expr {
    Assign {
        name: Token,
        value: Box<Expr>,
    },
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
    Logical {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },    
    Unary {
        operator: Token,
        right: Box<Expr>,
    },
    Variable {
        name: Token,
    },    
}

impl Expr {
    // Each expression variant accepts a visitor.
    pub fn accept<T>(&self, visitor: &mut impl Visitor<T>) -> Result<T, RuntimeError> {
        match self {
            Expr::Assign { name, value } => visitor.visit_assign_expr(name, value),
            Expr::Binary { left, operator, right } => visitor.visit_binary_expr(left, operator, right),
            Expr::Grouping { expression } => visitor.visit_grouping_expr(expression),
            Expr::Literal { value } => visitor.visit_literal_expr(value),
            Expr::Logical { left, operator, right } => visitor.visit_logical_expr(left, operator, right),
            Expr::Unary { operator, right } => visitor.visit_unary_expr(operator, right),
            Expr::Variable { name } => visitor.visit_variable_expr(name),
        }
    }
}