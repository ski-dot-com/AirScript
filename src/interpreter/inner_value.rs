use std::{cell::RefCell, fmt::Display, rc::Rc};
use crate::lexer::ESCAPE_SEQUENCES_FOR_DISPLAY;

#[derive(Clone)]
pub enum InnerValue {
    Int(i64),
    Float(f64),
    Str(String),
    Bool(bool),
    Symbol(String),
    None,
    List(Rc<RefCell<Vec<InnerValue>>>),
    Tuple(Rc<RefCell<Vec<InnerValue>>>),
    Object(Rc<RefCell<Object>>),
    BuiltinFunction(&'static str, fn(Vec<InnerValue>) -> InnerValue),
    BuiltinMethod(&'static str, fn(Rc<RefCell<Object>>, Vec<InnerValue>) -> InnerValue),
    BindedBuiltinMethod(&'static str, Rc<RefCell<Object>>, fn(Rc<RefCell<Object>>, Vec<InnerValue>) -> InnerValue),
    LooseList(Vec<InnerValue>),
    Pair(String, Box<InnerValue>),
}
impl Display for InnerValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InnerValue::Int(value) => write!(f, "{}", value),
            InnerValue::Float(value) => write!(f, "{}", value),
            InnerValue::Str(value) => {
                let escaped_value = value.chars().map(|c| {
                    for (escape_seq, escape_char) in ESCAPE_SEQUENCES_FOR_DISPLAY {
                        if c == *escape_char {
                            return escape_seq.to_string();
                        }
                    }
                    c.to_string()
                }).collect::<String>();
                write!(f, "\"{}\"", escaped_value)
            },
            InnerValue::Bool(value) => write!(f, "#{}", value),
            InnerValue::Symbol(value) => write!(f, "{}", value),
            InnerValue::None => write!(f, "#none"),
            InnerValue::List(values) => {
                let values_str: Vec<String> = values.borrow().iter().map(|v| format!("{}", v)).collect();
                write!(f, "[{}]", values_str.join(", "))
            },
            InnerValue::Tuple(values) => {
                let values_str: Vec<String> = values.borrow().iter().map(|v| format!("{}", v)).collect();
                write!(f, "({})", values_str.join(", "))
            },
            InnerValue::Object(obj) => {
                let fields_str: Vec<String> = obj.borrow().fields.iter().map(|(k, v)| format!("{}: {}", k, v)).collect();
                write!(f, "{{{}}}", fields_str.join(", "))
            },
            InnerValue::BuiltinFunction(name, _) => write!(f, "<builtin function {}>", name),
            InnerValue::BuiltinMethod(name, _) => write!(f, "<builtin method {}>", name),
            InnerValue::BindedBuiltinMethod(name, _, _) => write!(f, "<binded builtin method {}>", name),
            InnerValue::LooseList(values) => {
                let values_str: Vec<String> = values.iter().map(|v| format!("{}", v)).collect();
                write!(f, "{}", values_str.join(", "))
            },
            InnerValue::Pair(left, right) => write!(f, "{}: {}", left, right),
        }
    }
}
impl InnerValue {
    pub fn to_string(&self) -> String {
        match self {
            InnerValue::Str(value) => value.clone(),
            _ => format!("{}", self),
        }
    }
    pub fn list(values: Vec<InnerValue>) -> Self {
        InnerValue::List(Rc::new(RefCell::new(values)))
    }
    pub fn tuple(values: Vec<InnerValue>) -> Self {
        InnerValue::Tuple(Rc::new(RefCell::new(values)))
    }
    pub fn object(value: Object) -> Self {
        InnerValue::Object(Rc::new(RefCell::new(value)))
    }
    pub fn loose_list(values: Vec<InnerValue>) -> Self {
        InnerValue::LooseList(values)
    }
    pub fn pair(left: String, right: InnerValue) -> Self {
        InnerValue::Pair(left, Box::new(right))
    }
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