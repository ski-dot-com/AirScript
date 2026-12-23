use std::fmt::Display;

use thiserror::Error;
use crate::lexer::{Position, Token};

#[derive(Error, Debug)]
#[error("{position}: {body}")]
pub struct ParseError {
    #[source]
    pub body: ParseErrorKind,
    pub position: Position, // (line, column)
}

#[derive(Error, Debug)]
pub enum ParseErrorKind {
    #[error("ここには式が必要ですが、「{0}」は式として解釈できません。")]
    ExpectedExpressionButGotInvalidToken(String, Token),
    #[error("ここには式が必要ですが、末尾に式がありません。")]
    ExpectedExpressionButGotUnexpectedEndOfInput,
    #[error("配列が閉じていません。")]
    UnclosedArray,
    #[error("インデックスアクセスの括弧が閉じていません。")]
    UnclosedIndexAccess,
    #[error("オブジェクトが閉じていません。")]
    UnclosedObject,
    #[error("括弧が閉じていません。")]
    UnclosedParenthesis,
    #[error("関数呼び出しの括弧が閉じていません。")]
    UnclosedFunctionCall,
    #[error("式をそのまま続けることはできず、何かしらの中置演算子が必要ですが、「{0}」は中置演算子として解釈できません。")]
    ExpectedOperatorButGotInvalidToken(String, Token),
    #[error("括弧の種類が一致しません。{0}が閉じられる前に{1}が閉じられました。")]
    MismatchedParentheses(ParenthesisType, ParenthesisType),
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ParenthesisType {
    Parenthesis,
    Bracket,
    Brace,
}
impl Display for ParenthesisType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParenthesisType::Parenthesis => write!(f, "丸括弧"),
            ParenthesisType::Bracket => write!(f, "角括弧"),
            ParenthesisType::Brace => write!(f, "波括弧"),
        }
    }
}