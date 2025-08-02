use crate::ast::{Expr, Stmt, Visitor as ExprVisitor, StmtVisitor};
use crate::environment::Environment;
use crate::error::RuntimeError;
use crate::token::{LiteralValue, Token, TokenType};
use crate::value::{LoxFunction, LoxValue, NativeClock};
use std::cell::RefCell;
use std::rc::Rc;

pub enum ControlFlow {
    Return(LoxValue),
    Runtime(RuntimeError),
}

impl From<RuntimeError> for ControlFlow {
    fn from(err: RuntimeError) -> Self {
        ControlFlow::Runtime(err)
    }
}

pub struct Interpreter {
    environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        let globals = Rc::new(RefCell::new(Environment::new()));
        globals.borrow_mut().define(
            "clock".to_string(),
            LoxValue::Callable(Rc::new(NativeClock)),
        );
        Interpreter {
            environment: globals,
        }
    }

    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), RuntimeError> {
        for statement in statements {
            if let Err(control_flow) = self.execute(statement) {
                if let ControlFlow::Runtime(err) = control_flow {
                    return Err(err);
                }
            }
        }
        Ok(())
    }

    pub fn evaluate_single_expression(&mut self, expression: &Expr) -> Result<LoxValue, RuntimeError> {
        match self.evaluate(expression) {
            Ok(value) => Ok(value),
            Err(ControlFlow::Runtime(err)) => Err(err),
            Err(ControlFlow::Return(_)) => {
                Err(RuntimeError {
                    message: "Unexpected return from expression evaluation.".to_string(),
                    line: 0,
                })
            }
        }
    }

    pub fn execute_block(&mut self, statements: &[Stmt], environment: Rc<RefCell<Environment>>) -> Result<(), ControlFlow> {
        let previous = self.environment.clone();
        self.environment = environment;
        let result = (|| {
            for statement in statements {
                self.execute(statement)?;
            }
            Ok(())
        })();
        self.environment = previous;
        result
    }

    fn execute(&mut self, stmt: &Stmt) -> Result<(), ControlFlow> {
        stmt.accept(self)
    }

    fn evaluate(&mut self, expr: &Expr) -> Result<LoxValue, ControlFlow> {
        expr.accept(self)
    }
}

impl StmtVisitor<Result<(), ControlFlow>> for Interpreter {
    fn visit_function_stmt(&mut self, name: &Token, params: &[Token], body: &[Stmt]) -> Result<(), ControlFlow> {
        let function = LoxFunction::new(name, params, body, &self.environment);
        self.environment.borrow_mut().define(name.lexeme.clone(), LoxValue::Callable(Rc::new(function)));
        Ok(())
    }

    fn visit_return_stmt(&mut self, _keyword: &Token, value: &Option<Expr>) -> Result<(), ControlFlow> {
        let return_value = match value {
            Some(expr) => self.evaluate(expr)?,
            None => LoxValue::Nil,
        };
        Err(ControlFlow::Return(return_value))
    }

    fn visit_if_stmt(&mut self, condition: &Expr, then_branch: &Stmt, else_branch: &Option<Box<Stmt>>) -> Result<(), ControlFlow> {
        if self.evaluate(condition)?.is_truthy() {
            self.execute(then_branch)?;
        } else if let Some(else_stmt) = else_branch {
            self.execute(else_stmt)?;
        }
        Ok(())
    }

    fn visit_while_stmt(&mut self, condition: &Expr, body: &Stmt) -> Result<(), ControlFlow> {
        while self.evaluate(condition)?.is_truthy() {
            self.execute(body)?;
        }
        Ok(())
    }

    fn visit_block_stmt(&mut self, statements: &[Stmt]) -> Result<(), ControlFlow> {
        let new_env = Rc::new(RefCell::new(Environment::new_enclosed(&self.environment)));
        self.execute_block(statements, new_env)
    }

    fn visit_expression_stmt(&mut self, expression: &Expr) -> Result<(), ControlFlow> {
        self.evaluate(expression)?;
        Ok(())
    }

    fn visit_print_stmt(&mut self, expression: &Expr) -> Result<(), ControlFlow> {
        let value = self.evaluate(expression)?;
        println!("{}", value);
        Ok(())
    }

    fn visit_var_stmt(&mut self, name: &Token, initializer: &Option<Expr>) -> Result<(), ControlFlow> {
        let value = match initializer {
            Some(expr) => self.evaluate(expr)?,
            None => LoxValue::Nil,
        };
        self.environment.borrow_mut().define(name.lexeme.clone(), value);
        Ok(())
    }
}

impl ExprVisitor<Result<LoxValue, ControlFlow>> for Interpreter {
    fn visit_call_expr(&mut self, callee: &Expr, paren: &Token, arguments: &[Expr]) -> Result<LoxValue, ControlFlow> {
        let callee_val = self.evaluate(callee)?;
        let mut args = Vec::new();
        for arg_expr in arguments {
            args.push(self.evaluate(arg_expr)?);
        }
        if let LoxValue::Callable(function) = callee_val {
            if args.len() != function.arity() {
                return Err(RuntimeError::new(paren, &format!("Expected {} arguments but got {}.", function.arity(), args.len())).into());
            }
            function.call(self, args)
        } else {
            Err(RuntimeError::new(paren, "Can only call functions and classes.").into())
        }
    }

    fn visit_assign_expr(&mut self, name: &Token, value: &Expr) -> Result<LoxValue, ControlFlow> {
        let value = self.evaluate(value)?;
        self.environment.borrow_mut().assign(name, value.clone()).map_err(ControlFlow::Runtime)?;
        Ok(value)
    }
    
    fn visit_variable_expr(&mut self, name: &Token) -> Result<LoxValue, ControlFlow> {
        self.environment.borrow().get(name).map_err(ControlFlow::Runtime)
    }
    
    fn visit_logical_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<LoxValue, ControlFlow> {
        let left_val = self.evaluate(left)?;
        if operator.token_type == TokenType::Or {
            if left_val.is_truthy() { return Ok(left_val); }
        } else {
            if !left_val.is_truthy() { return Ok(left_val); }
        }
        self.evaluate(right)
    }
    
    fn visit_literal_expr(&mut self, value: &LiteralValue) -> Result<LoxValue, ControlFlow> {
        Ok(LoxValue::from(value))
    }

    fn visit_grouping_expr(&mut self, expression: &Expr) -> Result<LoxValue, ControlFlow> {
        self.evaluate(expression)
    }

    fn visit_unary_expr(&mut self, operator: &Token, right: &Expr) -> Result<LoxValue, ControlFlow> {
        let right_val = self.evaluate(right)?;
        match operator.token_type {
            TokenType::Minus => match right_val {
                LoxValue::Number(n) => Ok(LoxValue::Number(-n)),
                _ => Err(ControlFlow::Runtime(RuntimeError::new(operator, "Operand must be a number."))),
            },
            TokenType::Bang => Ok(LoxValue::Boolean(!right_val.is_truthy())),
            _ => unreachable!(),
        }
    }

    fn visit_binary_expr(&mut self, left: &Expr, operator: &Token, right: &Expr) -> Result<LoxValue, ControlFlow> {
        let left_val = self.evaluate(left)?;
        let right_val = self.evaluate(right)?;
        match operator.token_type {
            TokenType::Minus | TokenType::Slash | TokenType::Star | TokenType::Greater |
            TokenType::GreaterEqual | TokenType::Less | TokenType::LessEqual => {
                // FIX: The match expression now produces a Result, which is then unwrapped with `?`.
                let (left_num, right_num) = match (left_val, right_val) {
                    (LoxValue::Number(l), LoxValue::Number(r)) => Ok((l, r)),
                    _ => Err(ControlFlow::Runtime(RuntimeError::new(operator, "Operands must be numbers."))),
                }?;
                match operator.token_type {
                    TokenType::Minus => Ok(LoxValue::Number(left_num - right_num)),
                    TokenType::Slash => Ok(LoxValue::Number(left_num / right_num)),
                    TokenType::Star => Ok(LoxValue::Number(left_num * right_num)),
                    TokenType::Greater => Ok(LoxValue::Boolean(left_num > right_num)),
                    TokenType::GreaterEqual => Ok(LoxValue::Boolean(left_num >= right_num)),
                    TokenType::Less => Ok(LoxValue::Boolean(left_num < right_num)),
                    TokenType::LessEqual => Ok(LoxValue::Boolean(left_num <= right_num)),
                    _ => unreachable!(),
                }
            }
            TokenType::Plus => match (left_val, right_val) {
                (LoxValue::Number(l), LoxValue::Number(r)) => Ok(LoxValue::Number(l + r)),
                (LoxValue::String(l), LoxValue::String(r)) => Ok(LoxValue::String(l + &r)),
                _ => Err(ControlFlow::Runtime(RuntimeError::new(operator, "Operands must be two numbers or two strings."))),
            },
            TokenType::BangEqual => Ok(LoxValue::Boolean(left_val != right_val)),
            TokenType::EqualEqual => Ok(LoxValue::Boolean(left_val == right_val)),
            _ => unreachable!(),
        }
    }
}

// Helper to convert from AST literal to runtime value
impl From<&LiteralValue> for LoxValue {
    fn from(value: &LiteralValue) -> Self {
        match value {
            LiteralValue::Null => LoxValue::Nil,
            LiteralValue::Boolean(b) => LoxValue::Boolean(*b),
            LiteralValue::Number(n) => LoxValue::Number(*n),
            LiteralValue::String(s) => LoxValue::String(s.clone()),
        }
    }
}