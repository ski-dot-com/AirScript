use crate::{InnerValue, TokenStream, Token};

pub enum AstExpr {
    IntLiteral(i64),
    FloatLiteral(f64),
    StrLiteral(String),
    ListLiteral(Vec<AstExpr>),
    ObjectLiteral(Vec<(String, AstExpr)>),
    UnaryOp(String, Box<AstExpr>),
    BinaryOp(Box<AstExpr>, String, Box<AstExpr>),
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Precedence {
    Lowest,
    BoolUnary,
    AddSub,
    MulDiv,
    ArithUnary,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Negate,
    BitNot,
}
impl UnaryOp {
    pub fn precedence(&self) -> Precedence {
        match self {
            UnaryOp::Negate => Precedence::ArithUnary,
            UnaryOp::BitNot => Precedence::ArithUnary,
        }
    }
}
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}
impl BinaryOp {
    pub fn precedence(&self) -> Precedence {
        match self {
            BinaryOp::Add | BinaryOp::Subtract => Precedence::AddSub,
            BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => Precedence::MulDiv,
        }
    }
}
pub fn get_before_expr_oper(token: &Token) -> Option<UnaryOp> {
    match token {
        Token::Minus => Some(UnaryOp::Negate),
        Token::Tilde => Some(UnaryOp::BitNot),
        _ => None,
    }
}

pub enum AfterExprOper {
    BinaryOp(BinaryOp),
    UnaryOp(UnaryOp),
}

pub fn get_after_expr_oper(token: &Token) -> Option<AfterExprOper> {
    match token {
        Token::Plus => Some(AfterExprOper::BinaryOp(BinaryOp::Add)),
        Token::Minus => Some(AfterExprOper::BinaryOp(BinaryOp::Subtract)),
        Token::Asterisk => Some(AfterExprOper::BinaryOp(BinaryOp::Multiply)),
        Token::Slash => Some(AfterExprOper::BinaryOp(BinaryOp::Divide)),
        Token::Percent => Some(AfterExprOper::BinaryOp(BinaryOp::Modulo)),
        _ => None,
    }
}


fn parse_expression(tokens: &mut TokenStream) -> Result<(), String> {
    // Implement your expression parsing logic here
    Ok(())
}