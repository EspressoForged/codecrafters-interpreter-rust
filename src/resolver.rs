use crate::ast::{Expr, ExprKind, Stmt, StmtVisitor, Visitor as ExprVisitor};
use crate::error::ResolveError;
use crate::interpreter::Interpreter;
use crate::token::Token;
use std::collections::HashMap;

pub struct Resolver<'a> {
    interpreter: &'a mut Interpreter,
    scopes: Vec<HashMap<String, bool>>,
    errors: Vec<ResolveError>,
    current_function: FunctionType,
    current_class: ClassType,
}

#[derive(Clone, Copy, PartialEq)]
enum FunctionType {
    None,
    Function,
    Initializer,
    Method,
}

#[derive(Clone, Copy, PartialEq)]
enum ClassType {
    None,
    Class,
    Subclass,
}

impl<'a> Resolver<'a> {
    pub fn new(interpreter: &'a mut Interpreter) -> Self {
        Resolver {
            interpreter,
            scopes: Vec::new(),
            errors: Vec::new(),
            current_function: FunctionType::None,
            current_class: ClassType::None,
        }
    }

    pub fn resolve_stmts(mut self, statements: &[Stmt]) -> Result<(), Vec<ResolveError>> {
        for statement in statements {
            self.resolve_stmt(statement);
        }
        if self.errors.is_empty() {
            Ok(())
        } else {
            Err(self.errors)
        }
    }

    fn resolve_stmt(&mut self, stmt: &Stmt) {
        stmt.accept(self);
    }

    fn resolve_expr(&mut self, expr: &Expr) {
        expr.accept(self);
    }

    fn begin_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn end_scope(&mut self) {
        self.scopes.pop();
    }

    fn declare(&mut self, name: &Token) {
        if let Some(scope) = self.scopes.last_mut() {
            if scope.contains_key(&name.lexeme) {
                self.errors.push(ResolveError::new(
                    name,
                    "Already a variable with this name in this scope.",
                ));
            }
            scope.insert(name.lexeme.clone(), false);
        }
    }

    fn define(&mut self, name: &Token) {
        if let Some(scope) = self.scopes.last_mut() {
            scope.insert(name.lexeme.clone(), true);
        }
    }

    fn resolve_local(&mut self, expr: &Expr, name: &Token) {
        for (i, scope) in self.scopes.iter().rev().enumerate() {
            if scope.contains_key(&name.lexeme) {
                self.interpreter.resolve(expr, i);
                return;
            }
        }
    }

    fn resolve_function(&mut self, params: &[Token], body: &[Stmt], func_type: FunctionType) {
        let enclosing_function = self.current_function;
        self.current_function = func_type;

        self.begin_scope();
        for param in params {
            self.declare(param);
            self.define(param);
        }
        for stmt in body {
            self.resolve_stmt(stmt);
        }
        self.end_scope();

        self.current_function = enclosing_function;
    }
}

impl<'a> StmtVisitor<()> for Resolver<'a> {
    fn visit_class_stmt(&mut self, name: &Token, superclass: &Option<Expr>, methods: &[Stmt]) {
        let enclosing_class = self.current_class;
        self.current_class = ClassType::Class;
        self.declare(name);
        self.define(name);

        if let Some(sc) = superclass {
            if let ExprKind::Variable { name: sc_name } = &sc.kind {
                if name.lexeme == sc_name.lexeme {
                    self.errors.push(ResolveError::new(
                        sc_name,
                        "A class can't inherit from itself.",
                    ));
                }
            }
            self.current_class = ClassType::Subclass;
            self.resolve_expr(sc);
            self.begin_scope();
            self.scopes
                .last_mut()
                .unwrap()
                .insert("super".to_string(), true);
        }

        self.begin_scope();
        self.scopes
            .last_mut()
            .unwrap()
            .insert("this".to_string(), true);
        for stmt in methods {
            if let Stmt::Function {
                name: method_name,
                params,
                body,
            } = stmt
            {
                let declaration = if method_name.lexeme == "init" {
                    FunctionType::Initializer
                } else {
                    FunctionType::Method
                };
                self.resolve_function(params, body, declaration);
            }
        }
        self.end_scope();

        if superclass.is_some() {
            self.end_scope();
        }

        self.current_class = enclosing_class;
    }

    fn visit_block_stmt(&mut self, statements: &[Stmt]) {
        self.begin_scope();
        for stmt in statements {
            self.resolve_stmt(stmt);
        }
        self.end_scope();
    }

    fn visit_var_stmt(&mut self, name: &Token, initializer: &Option<Expr>) {
        self.declare(name);
        if let Some(init) = initializer {
            self.resolve_expr(init);
        }
        self.define(name);
    }

    fn visit_function_stmt(&mut self, name: &Token, params: &[Token], body: &[Stmt]) {
        self.declare(name);
        self.define(name);
        self.resolve_function(params, body, FunctionType::Function);
    }

    fn visit_expression_stmt(&mut self, expression: &Expr) {
        self.resolve_expr(expression);
    }

    fn visit_if_stmt(
        &mut self,
        condition: &Expr,
        then_branch: &Stmt,
        else_branch: &Option<Box<Stmt>>,
    ) {
        self.resolve_expr(condition);
        self.resolve_stmt(then_branch);
        if let Some(else_b) = else_branch {
            self.resolve_stmt(else_b);
        }
    }

    fn visit_print_stmt(&mut self, expression: &Expr) {
        self.resolve_expr(expression);
    }

    fn visit_return_stmt(&mut self, keyword: &Token, value: &Option<Expr>) {
        if self.current_function == FunctionType::None {
            self.errors.push(ResolveError::new(
                keyword,
                "Can't return from top-level code.",
            ));
        }
        if value.is_some() && self.current_function == FunctionType::Initializer {
            self.errors.push(ResolveError::new(
                keyword,
                "Can't return a value from an initializer.",
            ));
        }
        if let Some(val) = value {
            self.resolve_expr(val);
        }
    }

    fn visit_while_stmt(&mut self, condition: &Expr, body: &Stmt) {
        self.resolve_expr(condition);
        self.resolve_stmt(body);
    }
}

impl<'a> ExprVisitor<()> for Resolver<'a> {
    fn visit_super_expr(&mut self, expr: &Expr, keyword: &Token, _method: &Token) {
        match self.current_class {
            ClassType::None => self.errors.push(ResolveError::new(
                keyword,
                "Can't use 'super' outside of a class.",
            )),
            ClassType::Class => self.errors.push(ResolveError::new(
                keyword,
                "Can't use 'super' in a class with no superclass.",
            )),
            ClassType::Subclass => self.resolve_local(expr, keyword),
        }
    }

    fn visit_this_expr(&mut self, expr: &Expr, keyword: &Token) {
        if self.current_class == ClassType::None {
            self.errors.push(ResolveError::new(
                keyword,
                "Can't use 'this' outside of a class.",
            ));
            return;
        }
        self.resolve_local(expr, keyword);
    }

    fn visit_variable_expr(&mut self, expr: &Expr, name: &Token) {
        if let Some(scope) = self.scopes.last() {
            if let Some(defined) = scope.get(&name.lexeme) {
                if !*defined {
                    self.errors.push(ResolveError::new(
                        name,
                        "Can't read local variable in its own initializer.",
                    ));
                }
            }
        }
        self.resolve_local(expr, name);
    }

    fn visit_assign_expr(&mut self, expr: &Expr, name: &Token, value: &Expr) {
        self.resolve_expr(value);
        self.resolve_local(expr, name);
    }

    fn visit_binary_expr(&mut self, _expr: &Expr, left: &Expr, _operator: &Token, right: &Expr) {
        self.resolve_expr(left);
        self.resolve_expr(right);
    }

    fn visit_call_expr(&mut self, _expr: &Expr, callee: &Expr, _paren: &Token, arguments: &[Expr]) {
        self.resolve_expr(callee);
        for arg in arguments {
            self.resolve_expr(arg);
        }
    }

    fn visit_get_expr(&mut self, _expr: &Expr, object: &Expr, _name: &Token) {
        self.resolve_expr(object);
    }

    fn visit_grouping_expr(&mut self, _expr: &Expr, expression: &Expr) {
        self.resolve_expr(expression);
    }

    fn visit_literal_expr(&mut self, _expr: &Expr, _value: &crate::token::LiteralValue) {}

    fn visit_logical_expr(&mut self, _expr: &Expr, left: &Expr, _operator: &Token, right: &Expr) {
        self.resolve_expr(left);
        self.resolve_expr(right);
    }

    fn visit_set_expr(&mut self, _expr: &Expr, object: &Expr, _name: &Token, value: &Expr) {
        self.resolve_expr(value);
        self.resolve_expr(object);
    }

    fn visit_unary_expr(&mut self, _expr: &Expr, _operator: &Token, right: &Expr) {
        self.resolve_expr(right);
    }
}
