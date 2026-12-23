use crate::{ParseError, ParseErrorKind, Token, TokenStream, error::ParenthesisType};


pub enum AstExpr {
    IntLiteral(i64),
    FloatLiteral(f64),
    StrLiteral(String),
    ListLiteral(Box<AstExpr>),
    ObjectLiteral(Box<AstExpr>),
    Parenthesis(Box<AstExpr>),
    UnaryOp(UnaryOp, Box<AstExpr>),
    BinaryOp(Box<AstExpr>, BinaryOp, Box<AstExpr>),
    SymbolLiteral(String),
}
#[derive(Debug, Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Precedence {
    Lowest,
    LooseList,
    Expand,
    Pair,
    BoolUnary,
    AddSub,
    MulDiv,
    ArithUnary,
}
impl Precedence {
    pub fn associativity(&self) -> Associativity {
        match self {
            Precedence::Pair => Associativity::Right,
            _ => Associativity::Left,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum UnaryOp {
    Negate,
    BitNot,
    LooseListWrap,
    Spread,
}
impl UnaryOp {
    pub fn precedence(&self) -> Precedence {
        match self {
            UnaryOp::Negate => Precedence::ArithUnary,
            UnaryOp::BitNot => Precedence::ArithUnary,
            UnaryOp::Spread => Precedence::Expand,
            UnaryOp::LooseListWrap => Precedence::LooseList,
        }
    }
}
pub enum BinaryOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
    LooseListJoin,
    Pair,
}
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Associativity {
    Left,
    Right,
}
impl BinaryOp {
    pub fn precedence(&self) -> Precedence {
        match self {
            BinaryOp::Add | BinaryOp::Subtract => Precedence::AddSub,
            BinaryOp::Multiply | BinaryOp::Divide | BinaryOp::Modulo => Precedence::MulDiv,
            BinaryOp::LooseListJoin => Precedence::LooseList,
            BinaryOp::Pair => Precedence::Pair,
        }
    }
}

pub enum BeforeExprOper {
    UnaryOp(UnaryOp),
    ListLiteral,
    ObjectLiteral,
    Parenthesis,
}

pub fn get_before_expr_oper(token: &Token) -> Option<BeforeExprOper> {
    match token {
        Token::Minus => Some(BeforeExprOper::UnaryOp(UnaryOp::Negate)),
        Token::Tilde => Some(BeforeExprOper::UnaryOp(UnaryOp::BitNot)),
        Token::Ellipsis => Some(BeforeExprOper::UnaryOp(UnaryOp::Spread)),
        Token::LeftBracket => Some(BeforeExprOper::ListLiteral),
        Token::LeftBrace => Some(BeforeExprOper::ObjectLiteral),
        Token::LeftParen => Some(BeforeExprOper::Parenthesis),
        _ => None,
    }
}

pub enum AfterExprOper {
    BinaryOp(BinaryOp),
    UnaryOp(UnaryOp),
    CloseParen,
    CloseBracket,
    CloseBrace,
}

pub fn get_after_expr_oper(token: &Token) -> Option<AfterExprOper> {
    match token {
        Token::Plus => Some(AfterExprOper::BinaryOp(BinaryOp::Add)),
        Token::Minus => Some(AfterExprOper::BinaryOp(BinaryOp::Subtract)),
        Token::Asterisk => Some(AfterExprOper::BinaryOp(BinaryOp::Multiply)),
        Token::Slash => Some(AfterExprOper::BinaryOp(BinaryOp::Divide)),
        Token::Percent => Some(AfterExprOper::BinaryOp(BinaryOp::Modulo)),
        Token::Colon => Some(AfterExprOper::BinaryOp(BinaryOp::Pair)),
        _ => None,
    }
}

pub enum OperStackItem {
    UnaryOp(UnaryOp),
    BinaryOp(BinaryOp),
    ListLiteral,
    ObjectLiteral,
    Parenthesis,
}

pub fn parse_atom(tokens: &mut TokenStream) -> Result<AstExpr, ParseError> {
    let token_item = tokens.next().unwrap();
    match &token_item.token {
        Token::IntegerLiteral(value) => Ok(AstExpr::IntLiteral(*value)),
        Token::FloatLiteral(value) => Ok(AstExpr::FloatLiteral(*value)),
        Token::StringLiteral(value) => Ok(AstExpr::StrLiteral(value.clone())),
        Token::MultilineStringLiteral(value) => Ok(AstExpr::StrLiteral(value.clone())),
        Token::Identifier(name) => Ok(AstExpr::SymbolLiteral(name.clone())),
        // Token::LeftBracket => {
        //     let list_expr = parse_expression(tokens)?;
        //     let next_token = tokens.next().unwrap();
        //     if let Token::RightBracket = next_token.token {
        //         return Ok(AstExpr::ListLiteral(Box::new(list_expr)));
        //     } else if tokens.has_cur_or_after(&Token::RightBracket) {
        //         return Err(ParseError {
        //             body: ParseErrorKind::ExpectedOperatorButGotInvalidToken(next_token.string.clone(), next_token.token.clone()),
        //             position: next_token.start.clone(),
        //         });
        //     } else {
        //         return Err(ParseError {
        //             body: ParseErrorKind::UnclosedArray,
        //             position: tokens.peek().unwrap().start.clone(),
        //         });
        //     }
        // },
        // Token::LeftBrace => {
        //     let object_expr = parse_expression(tokens)?;
        //     if let Some(Token::RightBrace) = tokens.next().map(|t| &t.token) {
        //         return Ok(AstExpr::ObjectLiteral(Box::new(object_expr)));
        //     } else if tokens.has_cur_or_after(&Token::RightBrace) {
        //         let next_token = tokens.next().unwrap();
        //         return Err(ParseError {
        //             body: ParseErrorKind::ExpectedOperatorButGotInvalidToken(next_token.string.clone(), next_token.token.clone()),
        //             position: next_token.start.clone(),
        //         });
        //     } else {
        //         return Err(ParseError {
        //             body: ParseErrorKind::UnclosedObject,
        //             position: tokens.peek().unwrap().start.clone(),
        //         });
        //     }
        // },
        // Token::LeftParen => {
        //     let paren_expr = parse_expression(tokens)?;
        //     if let Some(Token::RightParen) = tokens.next().map(|t| &t.token) {
        //         return Ok(AstExpr::Parenthesis(Box::new(paren_expr)));
        //     } else if tokens.has_cur_or_after(&Token::RightParen) {
        //         let next_token = tokens.next().unwrap();
        //         return Err(ParseError {
        //             body: ParseErrorKind::ExpectedOperatorButGotInvalidToken(next_token.string.clone(), next_token.token.clone()),
        //             position: next_token.start.clone(),
        //         });
        //     } else {
        //         return Err(ParseError {
        //             body: ParseErrorKind::UnclosedParenthesis,
        //             position: tokens.peek().unwrap().start.clone(),
        //         });
        //     }
        // },
        Token::EOF => Err(ParseError {
            body: ParseErrorKind::ExpectedExpressionButGotUnexpectedEndOfInput,
            position: token_item.start.clone(),
        }),
        _ => Err(ParseError {
            body: ParseErrorKind::ExpectedExpressionButGotInvalidToken(token_item.string.clone(), token_item.token.clone()),
            position: token_item.start.clone(),
        }),
    }
}

fn check_oper_stack(oper_stack: &mut Vec<OperStackItem>, expr_stack: &mut Vec<AstExpr>, precedence: Precedence) {
    while let Some(top_oper) = oper_stack.last() {
        let top_precedence = match top_oper {
            OperStackItem::UnaryOp(unary_op) => unary_op.precedence(),
            OperStackItem::BinaryOp(binary_op) => binary_op.precedence(),
            OperStackItem::ListLiteral => Precedence::Lowest,
            OperStackItem::ObjectLiteral => Precedence::Lowest,
            OperStackItem::Parenthesis => Precedence::Lowest,
        };
        if top_precedence > precedence || (top_precedence == precedence && precedence.associativity() == Associativity::Left) {
            let top_oper = oper_stack.pop().unwrap();
            process_oper_stack_item(top_oper, expr_stack);
        } else {
            break;
        }
    }
}

fn process_oper_stack_item(oper_stack_item: OperStackItem, expr_stack: &mut Vec<AstExpr>) {
    match oper_stack_item {
        OperStackItem::UnaryOp(unary_op) => {
            let expr = expr_stack.pop().unwrap();
            expr_stack.push(AstExpr::UnaryOp(unary_op, Box::new(expr)));
        },
        OperStackItem::BinaryOp(binary_op) => {
            let right_expr = expr_stack.pop().unwrap();
            let left_expr = expr_stack.pop().unwrap();
            expr_stack.push(AstExpr::BinaryOp(Box::new(left_expr), binary_op, Box::new(right_expr)));
        },
        OperStackItem::ListLiteral => {
            let expr = expr_stack.pop().unwrap();
            expr_stack.push(AstExpr::ListLiteral(Box::new(expr)));
        },
        OperStackItem::ObjectLiteral => {
            let expr = expr_stack.pop().unwrap();
            expr_stack.push(AstExpr::ObjectLiteral(Box::new(expr)));
        },
        OperStackItem::Parenthesis => {
            let expr = expr_stack.pop().unwrap();
            expr_stack.push(AstExpr::Parenthesis(Box::new(expr)));
        },
    }
}

pub fn parse_expression(tokens: &mut TokenStream, terminating: bool) -> Result<AstExpr, ParseError> {
    let mut expr_stack: Vec<AstExpr> = Vec::new();
    let mut oper_stack: Vec<OperStackItem> = Vec::new();
    'main: loop {
        while let Some(before) = get_before_expr_oper(&tokens.peek().unwrap().token) {
            match before {
                BeforeExprOper::UnaryOp(unary_op) => {
                    oper_stack.push(OperStackItem::UnaryOp(unary_op));
                    tokens.next();
                },
                BeforeExprOper::ListLiteral => {
                    oper_stack.push(OperStackItem::ListLiteral);
                    tokens.next();
                },
                BeforeExprOper::ObjectLiteral => {
                    oper_stack.push(OperStackItem::ObjectLiteral);
                    tokens.next();
                },
                BeforeExprOper::Parenthesis => {
                    oper_stack.push(OperStackItem::Parenthesis);
                    tokens.next();
                },
            }
        };
        expr_stack.push(parse_atom(tokens)?);
        while let Some(after) = get_after_expr_oper(&tokens.peek().unwrap().token) {
            match after {
                AfterExprOper::BinaryOp(binary_op) => {
                    check_oper_stack(&mut oper_stack, &mut expr_stack, binary_op.precedence());
                    oper_stack.push(OperStackItem::BinaryOp(binary_op));
                    tokens.next();
                    continue 'main;
                },
                AfterExprOper::UnaryOp(unary_op) => {
                    check_oper_stack(&mut oper_stack, &mut expr_stack, unary_op.precedence());
                    oper_stack.push(OperStackItem::UnaryOp(unary_op));
                    tokens.next();
                },
                AfterExprOper::CloseParen => {
                    while let Some(top_oper) = oper_stack.pop() {
                        match top_oper {
                            OperStackItem::Parenthesis => break,
                            OperStackItem::ListLiteral | OperStackItem::ObjectLiteral => {
                                return Err(ParseError {
                                    body: ParseErrorKind::MismatchedParentheses(ParenthesisType::Parenthesis, if let OperStackItem::ListLiteral = top_oper { ParenthesisType::Bracket } else { ParenthesisType::Brace }),
                                    position: tokens.peek().unwrap().start.clone(),
                                });
                            },
                            _ => process_oper_stack_item(top_oper, &mut expr_stack),
                        }
                    }
                    tokens.next();
                },
                AfterExprOper::CloseBracket => {
                    while let Some(top_oper) = oper_stack.pop() {
                        match top_oper {
                            OperStackItem::ListLiteral => break,
                            OperStackItem::Parenthesis | OperStackItem::ObjectLiteral => {
                                return Err(ParseError {
                                    body: ParseErrorKind::MismatchedParentheses(ParenthesisType::Bracket, if let OperStackItem::Parenthesis = top_oper { ParenthesisType::Parenthesis } else { ParenthesisType::Brace }),
                                    position: tokens.peek().unwrap().start.clone(),
                                });
                            },
                            _ => process_oper_stack_item(top_oper, &mut expr_stack),
                        }
                    }
                    tokens.next();
                },
                AfterExprOper::CloseBrace => {
                    while let Some(top_oper) = oper_stack.pop() {
                        match top_oper {
                            OperStackItem::ObjectLiteral => break,
                            OperStackItem::Parenthesis | OperStackItem::ListLiteral => {
                                return Err(ParseError {
                                    body: ParseErrorKind::MismatchedParentheses(ParenthesisType::Brace, if let OperStackItem::Parenthesis = top_oper { ParenthesisType::Parenthesis } else { ParenthesisType::Bracket }),
                                    position: tokens.peek().unwrap().start.clone(),
                                });
                            },
                            _ => process_oper_stack_item(top_oper, &mut expr_stack),
                        }
                    }
                    tokens.next();
                },
            }
        }
        if terminating {
            if !matches!(tokens.peek().unwrap().token, Token::EOF) {
                let next_token = tokens.next().unwrap();
                return Err(ParseError {
                    body: ParseErrorKind::ExpectedOperatorButGotInvalidToken(next_token.string.clone(), next_token.token.clone()),
                    position: next_token.start.clone(),
                });
            }
        }
        while let Some(top_oper) = oper_stack.pop() {
            match top_oper {
                OperStackItem::Parenthesis => {
                    return Err(ParseError {
                        body: ParseErrorKind::UnclosedParenthesis,
                        position: tokens.peek().unwrap().start.clone(),
                    });
                },
                OperStackItem::ListLiteral => {
                    return Err(ParseError {
                        body: ParseErrorKind::UnclosedArray,
                        position: tokens.peek().unwrap().start.clone(),
                    });
                },
                OperStackItem::ObjectLiteral => {
                    return Err(ParseError {
                        body: ParseErrorKind::UnclosedObject,
                        position: tokens.peek().unwrap().start.clone(),
                    });
                },
                _ => process_oper_stack_item(top_oper, &mut expr_stack),
            }
        }
        assert!(expr_stack.len() == 1);
        return Ok(expr_stack.pop().unwrap());
    }
}
pub fn parse(tokens: &mut TokenStream) -> Result<AstExpr, ParseError> {
    parse_expression(tokens, true)
}