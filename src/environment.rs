// src/environment.rs
use crate::error::RuntimeError;
use crate::token::Token;
use crate::value::LoxValue;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Debug, Default)]
pub struct Environment {
    enclosing: Option<Rc<RefCell<Environment>>>,
    values: HashMap<String, LoxValue>,
}

impl Environment {
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new, nested (local) environment.
    pub fn new_enclosed(enclosing: &Rc<RefCell<Environment>>) -> Self {
        Environment {
            enclosing: Some(Rc::clone(enclosing)),
            values: HashMap::new(),
        }
    }

    /// Defines a new variable or re-assigns an existing one in the current scope.
    pub fn define(&mut self, name: String, value: LoxValue) {
        self.values.insert(name, value);
    }

    /// Gets a variable's value from the environment.
    pub fn get(&self, name: &Token) -> Result<LoxValue, RuntimeError> {
        if let Some(value) = self.values.get(&name.lexeme) {
            return Ok(value.clone());
        }

        if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow().get(name); // Recurse
        }

        Err(RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme)))
    }

    /// Assigns a new value to an *existing* variable.
    pub fn assign(&mut self, name: &Token, value: LoxValue) -> Result<(), RuntimeError> {
        if self.values.contains_key(&name.lexeme) {
            self.values.insert(name.lexeme.clone(), value);
            return Ok(());
        }
        
        if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow_mut().assign(name, value); // Recurse
        }

        Err(RuntimeError::new(name, &format!("Undefined variable '{}'.", name.lexeme)))
    }
}