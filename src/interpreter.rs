use crate::ast::{Expr, Stmt, Visitor as ExprVisitor, StmtVisitor};
use crate::environment::Environment;
use crate::error::RuntimeError;
use crate::token::{LiteralValue, Token, TokenType};
use crate::value::LoxValue;

use std::rc::Rc;
use std::cell::RefCell;

pub struct Interpreter {
    environment: Rc<RefCell<Environment>>,
}

impl Interpreter {
    pub fn new() -> Self {
        Interpreter {
            environment: Rc::new(RefCell::new(Environment::new())),
        }
    }

    // Method for executing a block in a new scope.
    pub fn execute_block(
        &mut self,
        statements: &[Stmt],
        environment: Rc<RefCell<Environment>>,
    ) -> Result<(), RuntimeError> {
        let previous = self.environment.clone();
        self.environment = environment;

        let result = (|| {
            for statement in statements {
                self.execute(statement)?;
            }
            Ok(())
        })();

        self.environment = previous; // Restore the previous environment
        result
    }

    /// The main entry point for executing a list of statements.
    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), RuntimeError> {
        for statement in statements {
            self.execute(statement)?;
        }
        Ok(())
    }

    pub fn evaluate_single_expression(&mut self, expression: &Expr) -> Result<LoxValue, RuntimeError> {
        self.evaluate(expression)
    }

    /// Helper that dispatches to the correct statement execution method.
    fn execute(&mut self, stmt: &Stmt) -> Result<(), RuntimeError> {
        stmt.accept(self)
    }

    /// Helper that dispatches to the correct expression evaluation method.
    fn evaluate(&mut self, expr: &Expr) -> Result<LoxValue, RuntimeError> {
        expr.accept(self)
    }
}

// Implementation for executing statements.
// Returns `Ok(())` on success, as statements don't produce values.
impl StmtVisitor<()> for Interpreter {
    fn visit_block_stmt(&mut self, statements: &[Stmt]) -> Result<(), RuntimeError> {
        // Create a new environment enclosed by the current one.
        let new_env = Rc::new(RefCell::new(Environment::new_enclosed(&self.environment)));
        self.execute_block(statements, new_env)
    }

    fn visit_expression_stmt(&mut self, expression: &Expr) -> Result<(), RuntimeError> {
        self.evaluate(expression)?;
        Ok(())
    }

    fn visit_print_stmt(&mut self, expression: &Expr) -> Result<(), RuntimeError> {
        let value = self.evaluate(expression)?;
        println!("{}", value);
        Ok(())
    }

    fn visit_var_stmt(
        &mut self,
        name: &Token,
        initializer: &Option<Expr>,
    ) -> Result<(), RuntimeError> {
        let value = match initializer {
            Some(expr) => self.evaluate(expr)?,
            None => LoxValue::Nil,
        };
        self.environment.borrow_mut().define(name.lexeme.clone(), value);
        Ok(())
    }
}

// Implementation for evaluating expressions.
impl ExprVisitor<LoxValue> for Interpreter {
    fn visit_variable_expr(&mut self, name: &Token) -> Result<LoxValue, RuntimeError> {
        self.environment.borrow().get(name)
    }

    fn visit_assign_expr(&mut self, name: &Token, value: &Expr) -> Result<LoxValue, RuntimeError> {
        let value = self.evaluate(value)?;
        self.environment.borrow_mut().assign(name, value.clone())?;
        Ok(value)
    }

    fn visit_literal_expr(&mut self, value: &LiteralValue) -> Result<LoxValue, RuntimeError> {
        Ok(match value {
            LiteralValue::Null => LoxValue::Nil,
            LiteralValue::Boolean(b) => LoxValue::Boolean(*b),
            LiteralValue::Number(n) => LoxValue::Number(*n),
            LiteralValue::String(s) => LoxValue::String(s.clone()),
        })
    }

    fn visit_grouping_expr(&mut self, expression: &Expr) -> Result<LoxValue, RuntimeError> {
        self.evaluate(expression)
    }

    fn visit_unary_expr(&mut self, operator: &Token, right: &Expr) -> Result<LoxValue, RuntimeError> {
        let right_val = self.evaluate(right)?;

        match operator.token_type {
            TokenType::Minus => match right_val {
                LoxValue::Number(n) => Ok(LoxValue::Number(-n)),
                _ => Err(RuntimeError::new(operator, "Operand must be a number.")),
            },
            TokenType::Bang => Ok(LoxValue::Boolean(!right_val.is_truthy())),
            _ => unreachable!(),
        }
    }

    fn visit_binary_expr(
        &mut self,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<LoxValue, RuntimeError> {
        // This logic is unchanged from Chapter 7, but it now uses the stateful `self`.
        let left_val = self.evaluate(left)?;
        let right_val = self.evaluate(right)?;

        match operator.token_type {
            TokenType::Minus | TokenType::Slash | TokenType::Star | TokenType::Greater |
            TokenType::GreaterEqual | TokenType::Less | TokenType::LessEqual => {
                let (left_num, right_num) = match (left_val, right_val) {
                    (LoxValue::Number(l), LoxValue::Number(r)) => Ok((l, r)),
                    _ => Err(RuntimeError::new(operator, "Operands must be numbers.")),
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
                _ => Err(RuntimeError::new(operator, "Operands must be two numbers or two strings.")),
            },
            
            TokenType::BangEqual => Ok(LoxValue::Boolean(left_val != right_val)),
            TokenType::EqualEqual => Ok(LoxValue::Boolean(left_val == right_val)),

            _ => unreachable!(),
        }
    }
}