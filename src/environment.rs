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

    pub fn new_enclosed(enclosing: &Rc<RefCell<Environment>>) -> Self {
        Environment {
            enclosing: Some(Rc::clone(enclosing)),
            values: HashMap::new(),
        }
    }

    pub fn define(&mut self, name: String, value: LoxValue) {
        self.values.insert(name, value);
    }

    pub fn get_at(&self, distance: usize, name: &str) -> Option<LoxValue> {
        if distance == 0 {
            self.values.get(name).cloned()
        } else if let Some(enclosing) = &self.enclosing {
            enclosing.borrow().get_at(distance - 1, name)
        } else {
            None
        }
    }

    pub fn assign_at(
        &mut self,
        distance: usize,
        name: &Token,
        value: LoxValue,
    ) -> Result<(), RuntimeError> {
        if distance == 0 {
            if self.values.contains_key(&name.lexeme) {
                self.values.insert(name.lexeme.clone(), value);
                return Ok(());
            }
        } else if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow_mut().assign_at(distance - 1, name, value);
        }

        // This should technically be an internal error if the resolver works correctly,
        // but we keep it for robustness.
        Err(RuntimeError::new(
            name,
            &format!("Undefined variable '{}'.", name.lexeme),
        ))
    }

    pub fn get(&self, name: &Token) -> Result<LoxValue, RuntimeError> {
        if let Some(value) = self.values.get(&name.lexeme) {
            return Ok(value.clone());
        }
        if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow().get(name);
        }
        Err(RuntimeError::new(
            name,
            &format!("Undefined variable '{}'.", name.lexeme),
        ))
    }

    pub fn assign(&mut self, name: &Token, value: LoxValue) -> Result<(), RuntimeError> {
        if self.values.contains_key(&name.lexeme) {
            self.values.insert(name.lexeme.clone(), value);
            return Ok(());
        }
        if let Some(enclosing) = &self.enclosing {
            return enclosing.borrow_mut().assign(name, value);
        }
        Err(RuntimeError::new(
            name,
            &format!("Undefined variable '{}'.", name.lexeme),
        ))
    }
}
