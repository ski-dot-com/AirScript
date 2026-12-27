pub mod inner_value;
use std::rc::Rc;

pub use inner_value::{InnerValue, Object, Class};

use crate::{AstExpr, BinaryOp, UnaryOp};



pub struct Environment {
    pub variables: std::collections::HashMap<String, InnerValue>,
    pub parent: Option<Rc<Environment>>,
}
impl Environment {
    pub fn new() -> Self {
        Self {
            variables: std::collections::HashMap::new(),
            parent: None,
        }
    }
    pub fn with_parent(parent: Rc<Environment>) -> Self {
        Self {
            variables: std::collections::HashMap::new(),
            parent: Some(parent),
        }
    }
    pub fn with_variables(self, variables: std::collections::HashMap<String, InnerValue>) -> Self {
        Self {
            variables,
            parent: self.parent,
        }
    }
    pub fn get_variable(&self, name: &str) -> Option<InnerValue> {
        self.variables.get(name).cloned().or_else(|| self.parent.as_ref().and_then(|p| p.get_variable(name)))
    }
    pub fn set_variable(&mut self, name: String, value: InnerValue) {
        self.variables.insert(name, value);
    }
}

pub struct Interpreter {
    pub global_env: Rc<Environment>,
}
impl Interpreter {
    pub fn new() -> Self {
        Self {
            global_env: Rc::new(Environment::new()),
        }
    }
    pub fn with_global_env(global_env: Rc<Environment>) -> Self {
        Self {
            global_env,
        }
    }
    pub fn interpret(&self, ast: AstExpr) -> Result<InnerValue, String> {
        match ast {
            AstExpr::FloatLiteral(value) => Ok(InnerValue::Float(value)),
            AstExpr::IntLiteral(value) => Ok(InnerValue::Int(value)),
            AstExpr::StrLiteral(value) => Ok(InnerValue::Str(value)),
            AstExpr::SymbolLiteral(value) => Ok(InnerValue::Symbol(value)),
            AstExpr::BinaryOp(left, op, right) => {
                let left_value = self.interpret(*left)?;
                let right_value = self.interpret(*right)?;
                match op {
                    BinaryOp::Add => {
                        match (left_value, right_value) {
                            (InnerValue::Int(l), InnerValue::Int(r)) => Ok(InnerValue::Int(l+r)),
                            (InnerValue::Float(l), InnerValue::Float(r)) => Ok(InnerValue::Float(l+r)),
                            (InnerValue::Int(l), InnerValue::Float(r)) => Ok(InnerValue::Float(l as f64 + r)),
                            (InnerValue::Float(l), InnerValue::Int(r)) => Ok(InnerValue::Float(l + r as f64)),
                            (InnerValue::Str(l), InnerValue::Str(r)) => Ok(InnerValue::Str(l + &r)),
                            (InnerValue::List(l), InnerValue::List(r)) => {
                                let mut new_list = l.borrow().clone();
                                new_list.extend(r.borrow().clone());
                                Ok(InnerValue::list(new_list))
                            },
                            (left_value, right_value) => Err(format!("「{0}」と「{1}」を足すことができません。", left_value, right_value)),
                        }
                    },
                    BinaryOp::Subtract => {
                        match (left_value, right_value) {
                            (InnerValue::Int(l), InnerValue::Int(r)) => Ok(InnerValue::Int(l-r)),
                            (InnerValue::Float(l), InnerValue::Float(r)) => Ok(InnerValue::Float(l-r)),
                            (InnerValue::Int(l), InnerValue::Float(r)) => Ok(InnerValue::Float(l as f64 - r)),
                            (InnerValue::Float(l), InnerValue::Int(r)) => Ok(InnerValue::Float(l - r as f64)),
                            (left_value, right_value) => Err(format!("「{0}」から「{1}」を引くことができません。", left_value, right_value)),
                        }
                    },
                    BinaryOp::Multiply => {
                        match (left_value, right_value) {
                            (InnerValue::Int(l), InnerValue::Int(r)) => Ok(InnerValue::Int(l*r)),
                            (InnerValue::Float(l), InnerValue::Float(r)) => Ok(InnerValue::Float(l*r)),
                            (InnerValue::Int(l), InnerValue::Float(r)) => Ok(InnerValue::Float(l as f64 * r)),
                            (InnerValue::Float(l), InnerValue::Int(r)) => Ok(InnerValue::Float(l * r as f64)),
                            (left_value, right_value) => Err(format!("「{0}」と「{1}」を掛けることができません。", left_value, right_value)),
                        }
                    },
                    BinaryOp::Divide => {
                        match (left_value, right_value) {
                            (InnerValue::Int(l), InnerValue::Int(r)) => {
                                if r == 0 {
                                    Err("0で割ることはできません。".to_string())
                                } else {
                                    Ok(InnerValue::Int(l/r))
                                }
                            },
                            (InnerValue::Float(l), InnerValue::Float(r)) => {
                                if r == 0.0 {
                                    Err("0で割ることはできません。".to_string())
                                } else {
                                    Ok(InnerValue::Float(l/r))
                                }
                            },
                            (InnerValue::Int(l), InnerValue::Float(r)) => {
                                if r == 0.0 {
                                    Err("0で割ることはできません。".to_string())
                                } else {
                                    Ok(InnerValue::Float(l as f64 / r))
                                }
                            },
                            (InnerValue::Float(l), InnerValue::Int(r)) => {
                                if r == 0 {
                                    Err("0で割ることはできません。".to_string())
                                } else {
                                    Ok(InnerValue::Float(l / r as f64))
                                }
                            },
                            (left_value, right_value) => Err(format!("「{0}」を「{1}」で割ることができません。", left_value, right_value)),
                        }
                    },
                    BinaryOp::Modulo => {
                        match (left_value, right_value) {
                            (InnerValue::Int(l), InnerValue::Int(r)) => {
                                if r == 0 {
                                    Err("0で割ることはできません。".to_string())
                                } else {
                                    Ok(InnerValue::Int(l%r))
                                }
                            },
                            (left_value, right_value) => Err(format!("「{0}」を「{1}」で割った余りを求めることができません。", left_value, right_value)),
                        }
                    },
                    BinaryOp::LooseListJoin => {
                        match (left_value, right_value) {
                            (InnerValue::LooseList(mut l), InnerValue::LooseList(r)) => {
                                l.extend(r);
                                Ok(InnerValue::LooseList(l))
                            },
                            (InnerValue::LooseList(mut l), r) => {
                                l.push(r);
                                Ok(InnerValue::LooseList(l))
                            },
                            (l, InnerValue::LooseList(mut r)) => {
                                let mut new_list = vec![l];
                                new_list.append(&mut r);
                                Ok(InnerValue::LooseList(new_list))
                            },
                            (l, r) => {
                                Ok(InnerValue::LooseList(vec![l, r]))
                            },
                        }
                    },
                    BinaryOp::Pair => {
                        match left_value {
                            InnerValue::Symbol(value) | InnerValue::Str(value) => Ok(InnerValue::Pair(value, Box::new(right_value))),
                            _ => Err(format!("「{0}」はペアの左辺として使用できません。ペアの左辺は文字列またはシンボルである必要があります。", left_value)),
                        }
                    },
                }
            },
            AstExpr::UnaryOp(op, expr) => {
                let value = self.interpret(*expr)?;
                match op {
                    UnaryOp::Negate => {
                        match value {
                            InnerValue::Int(v) => Ok(InnerValue::Int(-v)),
                            InnerValue::Float(v) => Ok(InnerValue::Float(-v)),
                            _ => Err(format!("「{0}」を負の値にすることはできません。", value)),
                        }
                    },
                    UnaryOp::BitNot => {
                        match value {
                            InnerValue::Int(v) => Ok(InnerValue::Int(!v)),
                            _ => Err(format!("「{0}」のビット反転を行うことはできません。", value)),
                        }
                    },
                    UnaryOp::Spread => {
                        match value {
                            InnerValue::LooseList(values) => Ok(InnerValue::LooseList(values)),
                            InnerValue::List(values) => Ok(InnerValue::LooseList(values.borrow().clone())),
                            InnerValue::Object(obj) => Ok(InnerValue::LooseList(obj.borrow().fields.iter().map(|(k, v)| InnerValue::Pair(k.clone(), Box::new(v.clone()))).collect())),
                            _ => Err(format!("「{0}」を展開することはできません。展開できるのはリストやオブジェクト、およびルーズリストのみです。", value)),
                        }
                    },
                    UnaryOp::LooseListWrap => {
                        match value {
                            InnerValue::LooseList(values) => Ok(InnerValue::LooseList(values)),
                            _ => Ok(InnerValue::LooseList(vec![value])),
                        }
                    },
                }
            },
            AstExpr::ListLiteral(expr) => {
                Ok(InnerValue::list(match self.interpret(*expr)? {
                    InnerValue::LooseList(value) => value,
                    value => vec![value],
                }))
            },
            AstExpr::Parenthesis(expr) => {
                Ok(match self.interpret(*expr)? {
                    InnerValue::LooseList(value) => InnerValue::tuple(value),
                    value => value
                })
            },
            AstExpr::ObjectLiteral(expr) => {
                let pairs = match self.interpret(*expr)? {
                    InnerValue::LooseList(pairs) => pairs,
                    pair => vec![pair]
                };
                let mut fields = std::collections::HashMap::new();
                for pair in pairs {
                    match pair {
                        InnerValue::Pair(key, value) => {
                            fields.insert(key, *value);
                        },
                        _ => return Err(format!("「{0}」はオブジェクトのフィールドとして使用できません。オブジェクトのフィールドはペアである必要があります。", pair)),
                    }
                }
                Ok(InnerValue::object(Object::new(None).with_fields(fields)))
            },
        }
    }
}