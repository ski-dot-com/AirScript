use std::{cell::RefCell, rc::Rc};

#[derive(Clone)]
pub enum InnerValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Symbol(String),
    None,
    List(Vec<InnerValue>),
    Object(Rc<RefCell<Object>>),
    BuiltinFunction(&'static str, fn(Vec<InnerValue>) -> InnerValue),
    BuiltinMethod(&'static str, fn(Rc<RefCell<Object>>, Vec<InnerValue>) -> InnerValue),
    BindedBuiltinMethod(&'static str, Rc<RefCell<Object>>, fn(Rc<RefCell<Object>>, Vec<InnerValue>) -> InnerValue),
    LooseList(Vec<InnerValue>),
    Pair(Box<InnerValue>, Box<InnerValue>),
}

pub struct Object {
    pub fields: std::collections::HashMap<String, InnerValue>,
    pub class: Option<Rc<Class>>,
}

impl Object {
    pub fn new(class: Option<Rc<Class>>) -> Self {
        Object {
            fields: std::collections::HashMap::new(),
            class,
        }
    }
    pub fn with_fields(self, fields: std::collections::HashMap<String, InnerValue>) -> Self {
        Object {
            fields,
            class: self.class,
        }
    }
    pub fn get_field(&self, name: &str) -> Option<InnerValue> {
        self.fields.get(name).cloned().or_else(|| self.class.as_ref().and_then(|c| c.get_field(name)))
    }
    pub fn set_field(&mut self, name: String, value: InnerValue) {
        self.fields.insert(name, value);
    }
}

pub struct Class {
    pub name: String,
    pub fields: std::collections::HashMap<String, InnerValue>,
    pub parent: Option<Rc<Class>>,
}

impl Class {
    pub fn new(name: String, parent: Option<Rc<Class>>) -> Self {
        Class {
            name,
            fields: std::collections::HashMap::new(),
            parent,
        }
    }
    pub fn with_fields(self, fields: std::collections::HashMap<String, InnerValue>) -> Self {
        Class {
            name: self.name,
            fields,
            parent: self.parent,
        }
    }
    pub fn get_field(&self, name: &str) -> Option<InnerValue> {
        self.fields.get(name).cloned().or_else(|| self.parent.as_ref().and_then(|p| p.get_field(name)))
    }
}