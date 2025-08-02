use crate::ast::Stmt;
use crate::environment::Environment;
use crate::error::RuntimeError;
use crate::interpreter::{ControlFlow, Interpreter};
use crate::token::Token;
use std::cell::RefCell;
use std::collections::HashMap;
use std::fmt;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};
use std::any::Any;

pub trait LoxCallable: fmt::Debug {
    fn arity(&self) -> usize;
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<LoxValue>) -> Result<LoxValue, ControlFlow>;
    fn to_string(&self) -> String;
    fn as_any(&self) -> &dyn Any;
}

impl dyn LoxCallable {
    pub fn downcast_rc<T: 'static>(self: Rc<Self>) -> Result<Rc<T>, Rc<dyn LoxCallable>> {
        if <dyn Any>::is::<T>(self.as_any()) {
            Ok(unsafe { Rc::from_raw(Rc::into_raw(self) as *const T) })
        } else {
            Err(self)
        }
    }
}

impl fmt::Display for dyn LoxCallable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.to_string())
    }
}

#[derive(Debug, Clone)]
pub enum LoxValue {
    Callable(Rc<dyn LoxCallable>),
    Instance(Rc<RefCell<LoxInstance>>),
    Number(f64),
    String(String),
    Boolean(bool),
    Nil,
}

impl PartialEq for LoxValue {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (LoxValue::Nil, LoxValue::Nil) => true,
            (LoxValue::Boolean(a), LoxValue::Boolean(b)) => a == b,
            (LoxValue::Number(a), LoxValue::Number(b)) => a == b,
            (LoxValue::String(a), LoxValue::String(b)) => a == b,
            (LoxValue::Callable(a), LoxValue::Callable(b)) => Rc::ptr_eq(a, b),
            (LoxValue::Instance(a), LoxValue::Instance(b)) => Rc::ptr_eq(a, b),
            _ => false,
        }
    }
}

impl LoxValue {
    pub fn is_truthy(&self) -> bool {
        match self {
            LoxValue::Nil => false,
            LoxValue::Boolean(b) => *b,
            _ => true,
        }
    }
}

impl fmt::Display for LoxValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LoxValue::Callable(c) => write!(f, "{}", c.to_string()),
            LoxValue::Instance(i) => write!(f, "{}", i.borrow().to_string()),
            LoxValue::Number(n) => write!(f, "{}", n),
            LoxValue::String(s) => write!(f, "{}", s),
            LoxValue::Boolean(b) => write!(f, "{}", b),
            LoxValue::Nil => write!(f, "nil"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct LoxClass {
    pub name: String,
    superclass: Option<Rc<LoxClass>>,
    methods: HashMap<String, LoxFunction>,
}

impl LoxClass {
    pub fn new(name: &str, superclass: Option<Rc<LoxClass>>, methods: HashMap<String, LoxFunction>) -> Self {
        LoxClass { name: name.to_string(), superclass, methods }
    }
    
    pub fn find_method(&self, name: &str) -> Option<LoxFunction> {
        if let Some(method) = self.methods.get(name) {
            return Some(method.clone());
        }
        if let Some(superclass) = &self.superclass {
            return superclass.find_method(name);
        }
        None
    }
}

impl LoxCallable for LoxClass {
    fn arity(&self) -> usize {
        if let Some(initializer) = self.find_method("init") {
            initializer.arity()
        } else {
            0
        }
    }
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<LoxValue>) -> Result<LoxValue, ControlFlow> {
        let instance = Rc::new(RefCell::new(LoxInstance::new(self.clone())));
        if let Some(initializer) = self.find_method("init") {
            initializer.bind(instance.clone()).call(interpreter, arguments)?;
        }
        Ok(LoxValue::Instance(instance))
    }
    fn to_string(&self) -> String { self.name.clone() }
    fn as_any(&self) -> &dyn Any { self }
}

#[derive(Debug, Clone)]
pub struct LoxInstance {
    class: LoxClass,
    fields: HashMap<String, LoxValue>,
}

impl LoxInstance {
    pub fn new(class: LoxClass) -> Self {
        LoxInstance { class, fields: HashMap::new() }
    }
    
    pub fn get(&self, name: &Token, self_ref: &Rc<RefCell<LoxInstance>>) -> Result<LoxValue, RuntimeError> {
        if let Some(value) = self.fields.get(&name.lexeme) {
            return Ok(value.clone());
        }
        if let Some(method) = self.class.find_method(&name.lexeme) {
            return Ok(LoxValue::Callable(Rc::new(method.bind(Rc::clone(self_ref)))));
        }
        Err(RuntimeError::new(name, &format!("Undefined property '{}'.", name.lexeme)))
    }

    pub fn set(&mut self, name: &Token, value: LoxValue) {
        self.fields.insert(name.lexeme.clone(), value);
    }
    
    pub fn to_string(&self) -> String {
        format!("{} instance", self.class.name)
    }
}

#[derive(Debug, Clone)]
pub struct LoxFunction {
    name: Token,
    params: Vec<Token>,
    body: Vec<Stmt>,
    closure: Rc<RefCell<Environment>>,
    is_initializer: bool,
}

impl LoxFunction {
    pub fn new(name: &Token, params: &[Token], body: &[Stmt], closure: &Rc<RefCell<Environment>>, is_initializer: bool) -> Self {
        LoxFunction {
            name: name.clone(),
            params: params.to_vec(),
            body: body.to_vec(),
            closure: Rc::clone(closure),
            is_initializer,
        }
    }
    
    pub fn bind(&self, instance: Rc<RefCell<LoxInstance>>) -> LoxFunction {
        let mut environment = Environment::new_enclosed(&self.closure);
        environment.define("this".to_string(), LoxValue::Instance(instance));
        LoxFunction::new(&self.name, &self.params, &self.body, &Rc::new(RefCell::new(environment)), self.is_initializer)
    }
}

impl LoxCallable for LoxFunction {
    fn arity(&self) -> usize { self.params.len() }
    fn call(&self, interpreter: &mut Interpreter, arguments: Vec<LoxValue>) -> Result<LoxValue, ControlFlow> {
        let mut environment = Environment::new_enclosed(&self.closure);
        for (i, param) in self.params.iter().enumerate() {
            environment.define(param.lexeme.clone(), arguments[i].clone());
        }
        match interpreter.execute_block(&self.body, Rc::new(RefCell::new(environment))) {
            Ok(()) => {
                if self.is_initializer {
                    Ok(self.closure.borrow().get_at(0, "this").unwrap())
                } else {
                    Ok(LoxValue::Nil)
                }
            },
            Err(ControlFlow::Return(value)) => {
                if self.is_initializer {
                    Ok(self.closure.borrow().get_at(0, "this").unwrap())
                } else {
                    Ok(value)
                }
            },
            Err(e) => Err(e),
        }
    }
    fn to_string(&self) -> String { format!("<fn {}>", self.name.lexeme) }
    fn as_any(&self) -> &dyn Any { self }
}

#[derive(Debug)]
pub struct NativeClock;
impl LoxCallable for NativeClock {
    fn arity(&self) -> usize { 0 }
    fn call(&self, _interpreter: &mut Interpreter, _arguments: Vec<LoxValue>) -> Result<LoxValue, ControlFlow> {
        let start = SystemTime::now();
        let since_the_epoch = start.duration_since(UNIX_EPOCH).expect("Time went backwards");
        Ok(LoxValue::Number(since_the_epoch.as_secs_f64()))
    }
    fn to_string(&self) -> String { "<native fn>".to_string() }
    fn as_any(&self) -> &dyn Any { self }
}