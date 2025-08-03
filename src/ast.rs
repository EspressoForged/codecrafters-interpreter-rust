use crate::token::{LiteralValue, Token};
use std::sync::atomic::{AtomicUsize, Ordering};

static EXPR_ID_COUNTER: AtomicUsize = AtomicUsize::new(0);

fn next_expr_id() -> usize {
    EXPR_ID_COUNTER.fetch_add(1, Ordering::Relaxed)
}

// --- Expression AST ---

pub trait Visitor<R> {
    fn visit_assign_expr(&mut self, expr: &Expr, name: &Token, value: &Expr) -> R;
    fn visit_binary_expr(&mut self, expr: &Expr, left: &Expr, operator: &Token, right: &Expr) -> R;
    fn visit_call_expr(
        &mut self,
        expr: &Expr,
        callee: &Expr,
        paren: &Token,
        arguments: &[Expr],
    ) -> R;
    fn visit_get_expr(&mut self, expr: &Expr, object: &Expr, name: &Token) -> R;
    fn visit_grouping_expr(&mut self, expr: &Expr, expression: &Expr) -> R;
    fn visit_literal_expr(&mut self, expr: &Expr, value: &LiteralValue) -> R;
    fn visit_logical_expr(&mut self, expr: &Expr, left: &Expr, operator: &Token, right: &Expr)
        -> R;
    fn visit_set_expr(&mut self, expr: &Expr, object: &Expr, name: &Token, value: &Expr) -> R;
    fn visit_super_expr(&mut self, expr: &Expr, keyword: &Token, method: &Token) -> R;
    fn visit_this_expr(&mut self, expr: &Expr, keyword: &Token) -> R;
    fn visit_unary_expr(&mut self, expr: &Expr, operator: &Token, right: &Expr) -> R;
    fn visit_variable_expr(&mut self, expr: &Expr, name: &Token) -> R;
}

#[derive(Debug, Clone)]
pub struct Expr {
    pub id: usize,
    pub kind: ExprKind,
}

#[derive(Debug, Clone)]
pub enum ExprKind {
    Assign {
        name: Token,
        value: Box<Expr>,
    },
    Binary {
        left: Box<Expr>,
        operator: Token,
        right: Box<Expr>,
    },
    Call {
        callee: Box<Expr>,
        paren: Token,
        arguments: Vec<Expr>,
    },
    Get {
        object: Box<Expr>,
        name: Token,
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
    Set {
        object: Box<Expr>,
        name: Token,
        value: Box<Expr>,
    },
    Super {
        keyword: Token,
        method: Token,
    },
    This {
        keyword: Token,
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
    pub fn new(kind: ExprKind) -> Self {
        Expr {
            id: next_expr_id(),
            kind,
        }
    }

    pub fn accept<R>(&self, visitor: &mut impl Visitor<R>) -> R {
        match &self.kind {
            ExprKind::Assign { name, value } => visitor.visit_assign_expr(self, name, value),
            ExprKind::Binary {
                left,
                operator,
                right,
            } => visitor.visit_binary_expr(self, left, operator, right),
            ExprKind::Call {
                callee,
                paren,
                arguments,
            } => visitor.visit_call_expr(self, callee, paren, arguments),
            ExprKind::Get { object, name } => visitor.visit_get_expr(self, object, name),
            ExprKind::Grouping { expression } => visitor.visit_grouping_expr(self, expression),
            ExprKind::Literal { value } => visitor.visit_literal_expr(self, value),
            ExprKind::Logical {
                left,
                operator,
                right,
            } => visitor.visit_logical_expr(self, left, operator, right),
            ExprKind::Set {
                object,
                name,
                value,
            } => visitor.visit_set_expr(self, object, name, value),
            ExprKind::Super { keyword, method } => visitor.visit_super_expr(self, keyword, method),
            ExprKind::This { keyword } => visitor.visit_this_expr(self, keyword),
            ExprKind::Unary { operator, right } => visitor.visit_unary_expr(self, operator, right),
            ExprKind::Variable { name } => visitor.visit_variable_expr(self, name),
        }
    }
}

// --- Statement AST ---

pub trait StmtVisitor<R> {
    fn visit_block_stmt(&mut self, statements: &[Stmt]) -> R;
    fn visit_class_stmt(&mut self, name: &Token, superclass: &Option<Expr>, methods: &[Stmt]) -> R;
    fn visit_expression_stmt(&mut self, expression: &Expr) -> R;
    fn visit_function_stmt(&mut self, name: &Token, params: &[Token], body: &[Stmt]) -> R;
    fn visit_if_stmt(
        &mut self,
        condition: &Expr,
        then_branch: &Stmt,
        else_branch: &Option<Box<Stmt>>,
    ) -> R;
    fn visit_print_stmt(&mut self, expression: &Expr) -> R;
    fn visit_return_stmt(&mut self, keyword: &Token, value: &Option<Expr>) -> R;
    fn visit_var_stmt(&mut self, name: &Token, initializer: &Option<Expr>) -> R;
    fn visit_while_stmt(&mut self, condition: &Expr, body: &Stmt) -> R;
}

#[derive(Debug, Clone)]
pub enum Stmt {
    Block {
        statements: Vec<Stmt>,
    },
    Class {
        name: Token,
        superclass: Option<Expr>,
        methods: Vec<Stmt>,
    },
    Expression(Expr),
    Function {
        name: Token,
        params: Vec<Token>,
        body: Vec<Stmt>,
    },
    If {
        condition: Expr,
        then_branch: Box<Stmt>,
        else_branch: Option<Box<Stmt>>,
    },
    Print(Expr),
    Return {
        keyword: Token,
        value: Option<Expr>,
    },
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
    pub fn accept<R>(&self, visitor: &mut impl StmtVisitor<R>) -> R {
        match self {
            Stmt::Block { statements } => visitor.visit_block_stmt(statements),
            Stmt::Class {
                name,
                superclass,
                methods,
            } => visitor.visit_class_stmt(name, superclass, methods),
            Stmt::Expression(expr) => visitor.visit_expression_stmt(expr),
            Stmt::Function { name, params, body } => {
                visitor.visit_function_stmt(name, params, body)
            }
            Stmt::If {
                condition,
                then_branch,
                else_branch,
            } => visitor.visit_if_stmt(condition, then_branch, else_branch),
            Stmt::Print(expr) => visitor.visit_print_stmt(expr),
            Stmt::Return { keyword, value } => visitor.visit_return_stmt(keyword, value),
            Stmt::Var { name, initializer } => visitor.visit_var_stmt(name, initializer),
            Stmt::While { condition, body } => visitor.visit_while_stmt(condition, body),
        }
    }
}
