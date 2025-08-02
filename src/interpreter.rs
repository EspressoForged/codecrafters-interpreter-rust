use crate::ast::{Expr, Visitor};
use crate::error::RuntimeError;
use crate::token::{LiteralValue, Token, TokenType};
use crate::value::LoxValue;

pub struct Interpreter;

impl Interpreter {
    pub fn new() -> Self {
        Interpreter
    }

    /// The main entry point for evaluating an expression AST.
    pub fn interpret(&mut self, expression: &Expr) -> Result<LoxValue, RuntimeError> {
        self.evaluate(expression)
    }

    /// A helper that dispatches to the correct visit method.
    fn evaluate(&mut self, expr: &Expr) -> Result<LoxValue, RuntimeError> {
        expr.accept(self)
    }

    /// Checks if operands are numbers and returns them as a tuple.
    fn check_number_operands(
        &self,
        operator: &Token,
        left: LoxValue,
        right: LoxValue,
    ) -> Result<(f64, f64), RuntimeError> {
        match (left, right) {
            (LoxValue::Number(l), LoxValue::Number(r)) => Ok((l, r)),
            _ => Err(RuntimeError::new(operator, "Operands must be numbers.")),
        }
    }
}

impl Visitor<LoxValue> for Interpreter {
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
            // Unreachable for a valid parser.
            _ => unreachable!(),
        }
    }

    fn visit_binary_expr(
        &mut self,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<LoxValue, RuntimeError> {
        let left_val = self.evaluate(left)?;
        let right_val = self.evaluate(right)?;

        match operator.token_type {
            // Arithmetic operators
            TokenType::Minus | TokenType::Slash | TokenType::Star |
            TokenType::Greater | TokenType::GreaterEqual |
            TokenType::Less | TokenType::LessEqual => {
                let (left_num, right_num) =
                    self.check_number_operands(operator, left_val, right_val)?;
                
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
            
            // Equality operators
            TokenType::BangEqual => Ok(LoxValue::Boolean(left_val != right_val)),
            TokenType::EqualEqual => Ok(LoxValue::Boolean(left_val == right_val)),

            // Unreachable for a valid parser.
            _ => unreachable!(),
        }
    }
}