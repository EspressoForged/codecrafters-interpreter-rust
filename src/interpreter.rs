use crate::ast::{Expr, Stmt, StmtVisitor, Visitor as ExprVisitor};
use crate::environment::Environment;
use crate::error::RuntimeError;
use crate::token::{LiteralValue, Token, TokenType};
use crate::value::{LoxCallable, LoxClass, LoxFunction, LoxValue, NativeClock};
use std::cell::RefCell;
use std::collections::HashMap;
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
    globals: Rc<RefCell<Environment>>,
    environment: Rc<RefCell<Environment>>,
    locals: HashMap<usize, usize>,
}

impl Interpreter {
    pub fn new() -> Self {
        let globals = Rc::new(RefCell::new(Environment::new()));
        globals.borrow_mut().define(
            "clock".to_string(),
            LoxValue::Callable(Rc::new(NativeClock)),
        );
        Interpreter {
            globals: Rc::clone(&globals),
            environment: Rc::clone(&globals),
            locals: HashMap::new(),
        }
    }

    pub fn interpret(&mut self, statements: &[Stmt]) -> Result<(), RuntimeError> {
        for statement in statements {
            if let Err(ControlFlow::Runtime(err)) = self.execute(statement) {
                return Err(err);
            }
        }
        Ok(())
    }

    pub fn resolve(&mut self, expr: &Expr, depth: usize) {
        self.locals.insert(expr.id, depth);
    }

    pub fn evaluate_single_expression(
        &mut self,
        expression: &Expr,
    ) -> Result<LoxValue, RuntimeError> {
        match self.evaluate(expression) {
            Ok(value) => Ok(value),
            Err(ControlFlow::Runtime(err)) => Err(err),
            Err(ControlFlow::Return(_)) => Err(RuntimeError {
                message: "Unexpected return from expression evaluation.".to_string(),
                line: 0,
            }),
        }
    }

    pub fn execute_block(
        &mut self,
        statements: &[Stmt],
        environment: Rc<RefCell<Environment>>,
    ) -> Result<(), ControlFlow> {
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

    fn lookup_variable(&self, name: &Token, expr: &Expr) -> Result<LoxValue, RuntimeError> {
        if let Some(distance) = self.locals.get(&expr.id) {
            self.environment
                .borrow()
                .get_at(*distance, &name.lexeme)
                .ok_or_else(|| {
                    RuntimeError::new(name, "Internal error: Resolved variable not found.")
                })
        } else {
            self.globals.borrow().get(name)
        }
    }
}

impl StmtVisitor<Result<(), ControlFlow>> for Interpreter {
    fn visit_class_stmt(
        &mut self,
        name: &Token,
        superclass: &Option<Expr>,
        methods: &[Stmt],
    ) -> Result<(), ControlFlow> {
        let superclass_val = if let Some(sc_expr) = superclass {
            let val = self.evaluate(sc_expr)?;
            if let LoxValue::Callable(sc) = val {
                if let Ok(class) = sc.downcast_rc::<LoxClass>() {
                    Some(class)
                } else {
                    return Err(RuntimeError::new(name, "Superclass must be a class.").into());
                }
            } else {
                return Err(RuntimeError::new(name, "Superclass must be a class.").into());
            }
        } else {
            None
        };

        self.environment
            .borrow_mut()
            .define(name.lexeme.clone(), LoxValue::Nil);

        let mut prev_env = None;
        if let Some(sc) = &superclass_val {
            let new_env = Rc::new(RefCell::new(Environment::new_enclosed(&self.environment)));
            let superclass_clone: Rc<LoxClass> = Rc::clone(sc);
            let super_callable: Rc<dyn LoxCallable> = superclass_clone;

            new_env
                .borrow_mut()
                .define("super".to_string(), LoxValue::Callable(super_callable));
            prev_env = Some(self.environment.clone());
            self.environment = new_env;
        }

        let mut class_methods = HashMap::new();
        for method_stmt in methods {
            if let Stmt::Function {
                name: method_name,
                params,
                body,
            } = method_stmt
            {
                let is_initializer = method_name.lexeme == "init";
                let function =
                    LoxFunction::new(method_name, params, body, &self.environment, is_initializer);
                class_methods.insert(method_name.lexeme.clone(), function);
            }
        }

        if let Some(enclosing) = prev_env {
            self.environment = enclosing;
        }

        let class = LoxValue::Callable(Rc::new(LoxClass::new(
            &name.lexeme,
            superclass_val,
            class_methods,
        )));
        self.environment.borrow_mut().assign(name, class)?;
        Ok(())
    }

    fn visit_function_stmt(
        &mut self,
        name: &Token,
        params: &[Token],
        body: &[Stmt],
    ) -> Result<(), ControlFlow> {
        let function = LoxFunction::new(name, params, body, &self.environment, false);
        self.environment
            .borrow_mut()
            .define(name.lexeme.clone(), LoxValue::Callable(Rc::new(function)));
        Ok(())
    }

    fn visit_return_stmt(
        &mut self,
        _keyword: &Token,
        value: &Option<Expr>,
    ) -> Result<(), ControlFlow> {
        let return_value = match value {
            Some(expr) => self.evaluate(expr)?,
            None => LoxValue::Nil,
        };
        Err(ControlFlow::Return(return_value))
    }

    fn visit_if_stmt(
        &mut self,
        condition: &Expr,
        then_branch: &Stmt,
        else_branch: &Option<Box<Stmt>>,
    ) -> Result<(), ControlFlow> {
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
        println!("{value}");
        Ok(())
    }

    fn visit_var_stmt(
        &mut self,
        name: &Token,
        initializer: &Option<Expr>,
    ) -> Result<(), ControlFlow> {
        let value = match initializer {
            Some(expr) => self.evaluate(expr)?,
            None => LoxValue::Nil,
        };
        self.environment
            .borrow_mut()
            .define(name.lexeme.clone(), value);
        Ok(())
    }
}

impl ExprVisitor<Result<LoxValue, ControlFlow>> for Interpreter {
    fn visit_super_expr(
        &mut self,
        expr: &Expr,
        keyword: &Token,
        method: &Token,
    ) -> Result<LoxValue, ControlFlow> {
        let distance = self.locals.get(&expr.id).unwrap();
        let superclass_val = self
            .environment
            .borrow()
            .get_at(*distance, "super")
            .unwrap();
        let this_instance_val = self
            .environment
            .borrow()
            .get_at(*distance - 1, "this")
            .unwrap();

        if let LoxValue::Callable(superclass_callable) = superclass_val {
            if let Ok(superclass) = superclass_callable.downcast_rc::<LoxClass>() {
                if let Some(method_fn) = superclass.find_method(&method.lexeme) {
                    if let LoxValue::Instance(instance) = this_instance_val {
                        return Ok(LoxValue::Callable(Rc::new(method_fn.bind(instance))));
                    }
                } else {
                    return Err(RuntimeError::new(
                        method,
                        &format!("Undefined property '{}'.", method.lexeme),
                    )
                    .into());
                }
            }
        }
        Err(RuntimeError::new(keyword, "Invalid 'super' usage.").into())
    }

    fn visit_get_expr(
        &mut self,
        _expr: &Expr,
        object: &Expr,
        name: &Token,
    ) -> Result<LoxValue, ControlFlow> {
        let object_val = self.evaluate(object)?;
        if let LoxValue::Instance(instance) = &object_val {
            return instance.borrow().get(name, instance).map_err(Into::into);
        }
        Err(RuntimeError::new(name, "Only instances have properties.").into())
    }

    fn visit_set_expr(
        &mut self,
        _expr: &Expr,
        object: &Expr,
        name: &Token,
        value: &Expr,
    ) -> Result<LoxValue, ControlFlow> {
        let object_val = self.evaluate(object)?;
        if let LoxValue::Instance(instance) = object_val {
            let value_val = self.evaluate(value)?;
            instance.borrow_mut().set(name, value_val.clone());
            return Ok(value_val);
        }
        Err(RuntimeError::new(name, "Only instances have fields.").into())
    }

    fn visit_this_expr(&mut self, expr: &Expr, keyword: &Token) -> Result<LoxValue, ControlFlow> {
        self.lookup_variable(keyword, expr).map_err(Into::into)
    }

    fn visit_variable_expr(&mut self, expr: &Expr, name: &Token) -> Result<LoxValue, ControlFlow> {
        self.lookup_variable(name, expr).map_err(Into::into)
    }

    fn visit_assign_expr(
        &mut self,
        expr: &Expr,
        name: &Token,
        value: &Expr,
    ) -> Result<LoxValue, ControlFlow> {
        let value = self.evaluate(value)?;
        if let Some(distance) = self.locals.get(&expr.id) {
            self.environment
                .borrow_mut()
                .assign_at(*distance, name, value.clone())?;
        } else {
            self.globals.borrow_mut().assign(name, value.clone())?;
        }
        Ok(value)
    }

    fn visit_call_expr(
        &mut self,
        _expr: &Expr,
        callee: &Expr,
        paren: &Token,
        arguments: &[Expr],
    ) -> Result<LoxValue, ControlFlow> {
        let callee_val = self.evaluate(callee)?;
        let mut args = Vec::new();
        for arg_expr in arguments {
            args.push(self.evaluate(arg_expr)?);
        }
        if let LoxValue::Callable(function) = callee_val {
            if args.len() != function.arity() {
                return Err(RuntimeError::new(
                    paren,
                    &format!(
                        "Expected {} arguments but got {}.",
                        function.arity(),
                        args.len()
                    ),
                )
                .into());
            }
            function.call(self, args)
        } else {
            Err(RuntimeError::new(paren, "Can only call functions and classes.").into())
        }
    }

    fn visit_binary_expr(
        &mut self,
        _expr: &Expr,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<LoxValue, ControlFlow> {
        let left_val = self.evaluate(left)?;
        let right_val = self.evaluate(right)?;
        match operator.token_type {
            TokenType::Minus
            | TokenType::Slash
            | TokenType::Star
            | TokenType::Greater
            | TokenType::GreaterEqual
            | TokenType::Less
            | TokenType::LessEqual => {
                let (left_num, right_num) = match (left_val, right_val) {
                    (LoxValue::Number(l), LoxValue::Number(r)) => Ok((l, r)),
                    _ => Err(ControlFlow::Runtime(RuntimeError::new(
                        operator,
                        "Operands must be numbers.",
                    ))),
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
                _ => Err(ControlFlow::Runtime(RuntimeError::new(
                    operator,
                    "Operands must be two numbers or two strings.",
                ))),
            },
            TokenType::BangEqual => Ok(LoxValue::Boolean(left_val != right_val)),
            TokenType::EqualEqual => Ok(LoxValue::Boolean(left_val == right_val)),
            _ => unreachable!(),
        }
    }

    fn visit_logical_expr(
        &mut self,
        _expr: &Expr,
        left: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<LoxValue, ControlFlow> {
        let left_val = self.evaluate(left)?;
        if operator.token_type == TokenType::Or {
            if left_val.is_truthy() {
                return Ok(left_val);
            }
        } else if !left_val.is_truthy() {
            return Ok(left_val);
        }
        self.evaluate(right)
    }

    fn visit_literal_expr(
        &mut self,
        _expr: &Expr,
        value: &LiteralValue,
    ) -> Result<LoxValue, ControlFlow> {
        Ok(LoxValue::from(value))
    }

    fn visit_grouping_expr(
        &mut self,
        _expr: &Expr,
        expression: &Expr,
    ) -> Result<LoxValue, ControlFlow> {
        self.evaluate(expression)
    }

    fn visit_unary_expr(
        &mut self,
        _expr: &Expr,
        operator: &Token,
        right: &Expr,
    ) -> Result<LoxValue, ControlFlow> {
        let right_val = self.evaluate(right)?;
        match operator.token_type {
            TokenType::Minus => match right_val {
                LoxValue::Number(n) => Ok(LoxValue::Number(-n)),
                _ => Err(ControlFlow::Runtime(RuntimeError::new(
                    operator,
                    "Operand must be a number.",
                ))),
            },
            TokenType::Bang => Ok(LoxValue::Boolean(!right_val.is_truthy())),
            _ => unreachable!(),
        }
    }
}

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
