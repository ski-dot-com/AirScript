use std::rc::Rc;

use logos::{Logos, Skip};

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t\f]+")]
#[logos(extras = Extras)]
pub enum Token {
    #[token("#")]
    Hash,
    #[token("$")]
    Dollar,
    #[token("@")]
    At,
    #[token("!")]
    BoolNot,
    #[token("~")]
    Tilde,
    #[token("%")]
    Percent,
    #[token("^^")]
    BoolXor,
    #[token("^")]
    BitwiseXor,
    #[token("&&")]
    BoolAnd,
    #[token("&")]
    Ampersand,
    #[token("||")]
    BoolOr,
    #[token("|")]
    BitwiseOr,
    #[token("==")]
    Equal,
    #[token("!=")]
    NotEqual,
    #[token("<=")]
    LessEqual,
    #[token(">=")]
    GreaterEqual,
    #[token("<")]
    Less,
    #[token(">")]
    Greater,
    #[token("=")]
    Assign,
    #[token("=>")]
    FatArrow,
    #[token("->")]
    ThinArrow,
    #[token("**")]
    Power,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Asterisk,
    #[token("/")]
    Slash,
    #[token("(")]
    LeftParen,
    #[token(")")]
    RightParen,
    #[token("[")]
    LeftBracket,
    #[token("]")]
    RightBracket,
    #[token("{")]
    LeftBrace,
    #[token("}")]
    RightBrace,
    #[token(",")]
    Comma,
    #[token(";")]
    Semicolon,
    #[token(":")]
    Colon,
    #[token("...")]
    Ellipsis,
    #[token(".")]
    Dot,
    #[regex(r"0x[0-9a-fA-F]+", |x| i64::from_str_radix(&x.slice()[2..], 16).ok())]
    #[regex(r"0b[01]+", |x| i64::from_str_radix(&x.slice()[2..], 2).ok())]
    #[regex(r"0o[0-7]+", |x| i64::from_str_radix(&x.slice()[2..], 8).ok())]
    #[regex(r"[1-9][0-9]*|0", |x| x.slice().parse::<i64>().ok())]
    IntegerLiteral(i64),
    #[regex(r"0x[0-9a-fA-F]+\.[0-9a-fA-F]+([pP][+-]?[0-9]+)?", |x| hexfloat2::parse::<f64>(x.slice()).ok())]
    #[regex(r"[0-9]+\.[0-9]+([eE][+-]?[0-9]+)?", |x| x.slice().parse::<f64>().ok())]
    FloatLiteral(f64),
    #[regex(r#""([^"\\\n]|\\[^\n])*"#)]
    #[regex(r#"'([^'\\\n]|\\[^\n])*'"#)]
    StringLiteral,
    #[regex(r#""""([^\\]|\\)*?""""#, string_literal_callback)]
    #[regex(r#"'''([^\\]|\\)*?'''"#, string_literal_callback)]
    MultilineStringLiteral,
    #[regex(r"[\p{alpha}_][\p{alpha}\p{N}_]*")]
    Identifier,
    #[regex(r"\r?\n", newline_callback)]
    Newline,
}

fn newline_callback(lexer: &mut logos::Lexer<Token>) -> Skip {
        lexer.extras = Extras {
            line: lexer.extras.line + 1,
            last_newline_index: lexer.span().end,
            old_line: lexer.extras.line,
            old_last_newline_index: lexer.extras.last_newline_index
        };
        Skip
}
fn string_literal_callback(lexer: &mut logos::Lexer<Token>) -> () {
    let src = &lexer.source()[lexer.span().start..lexer.span().end];
    if let Some(last_newline) = src.rfind('\n') {
        lexer.extras = Extras {
            line: lexer.extras.line + src.matches('\n').count(),
            last_newline_index: last_newline + lexer.span().start + 1,
            old_line: lexer.extras.line,
            old_last_newline_index: lexer.extras.last_newline_index
        }; // (lexer.extras.0 + src.matches('\n').count(), last_newline + 1)
    }
}

pub struct Extras {
    line: usize,
    last_newline_index: usize,
    old_line: usize,
    old_last_newline_index: usize,
}
impl Default for Extras {
    fn default() -> Self {
        Extras {
            line: 1,
            last_newline_index: 0,
            old_line: 0,
            old_last_newline_index: 0,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Position {
    pub line: usize,
    pub column: usize,
}
#[derive(Clone)]
pub struct TokenItem {
    pub token: Token,
    pub start: Position,
    pub end: Position,
}

#[derive(Clone)]
pub struct TokenStream {
    pub tokens: Rc<Vec<TokenItem>>,
    pub position: usize,
}

impl TokenStream {
    pub fn tokenize(source: &str) -> Result<TokenStream, String> {
        let mut lexer = Token::lexer(source);
        let mut tokens = Vec::new();
        while let Some(res) = lexer.next() {
            match res {
                Ok(token) => {
                    if matches!(token, Token::Newline) {
                        continue;
                    }
                    let start_line = if matches!(token, Token::MultilineStringLiteral) {
                        lexer.extras.old_line
                    } else {
                        lexer.extras.line
                    };
                    let span = lexer.span();
                    let start_column = source[(if matches!(token, Token::MultilineStringLiteral) {
                        lexer.extras.old_last_newline_index
                    } else {
                        lexer.extras.last_newline_index
                    })..span.start].chars().count()+1;
                    let end_column = source[lexer.extras.last_newline_index..span.end].chars().count();
                    tokens.push(TokenItem {
                        token,
                        start: Position { line: start_line, column: start_column },
                        end: Position { line: lexer.extras.line, column: end_column },
                    });
                }
                Err(_) => {
                    let line = lexer.extras.line;
                    let column = source[lexer.extras.last_newline_index..lexer.span().start].chars().count()+1;
                    Err(format!(
                        "({}行目, {}列目) 「{}」を解釈できませんでした。",
                        line,
                        column,
                        &source[lexer.span().start..lexer.span().end]
                    ))?;
                }
            }
        }
        Ok(TokenStream { tokens: Rc::new(tokens), position: 0 })
    }

    pub fn peek(&self) -> Option<&TokenItem> {
        self.tokens.get(self.position)
    }
    pub fn peek_offset(&self, offset: isize) -> Option<&TokenItem> {
        let tmp = self.position as isize + offset;
        if tmp < 0 || tmp >= self.tokens.len() as isize {
            return None;
        }
        Some(&self.tokens[tmp as usize])
    }
    pub fn next(&mut self) -> Option<&TokenItem> {
        let token = self.tokens.get(self.position);
        if token.is_some() {
            self.position += 1;
        }
        token
    }
    pub fn finished(&self) -> bool {
        self.position >= self.tokens.len()
    }
    pub fn reset(&mut self) {
        self.position = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenizer_simple() {
        let source = "#let x = 5;";
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 6);
        assert_eq!(token_stream.tokens[0].token, Token::Hash);
        assert_eq!(token_stream.tokens[0].start.line, 1);
        assert_eq!(token_stream.tokens[0].start.column, 1);
        assert_eq!(token_stream.tokens[0].end.line, 1);
        assert_eq!(token_stream.tokens[0].end.column, 1);
        assert_eq!(token_stream.tokens[1].token, Token::Identifier);
        assert_eq!(token_stream.tokens[1].start.line, 1);
        assert_eq!(token_stream.tokens[1].start.column, 2);
        assert_eq!(token_stream.tokens[1].end.line, 1);
        assert_eq!(token_stream.tokens[1].end.column, 4);
        assert_eq!(token_stream.tokens[2].token, Token::Identifier);
        assert_eq!(token_stream.tokens[2].start.line, 1);
        assert_eq!(token_stream.tokens[2].start.column, 6);
        assert_eq!(token_stream.tokens[2].end.line, 1);
        assert_eq!(token_stream.tokens[2].end.column, 6);
        assert_eq!(token_stream.tokens[3].token, Token::Assign);
        assert_eq!(token_stream.tokens[3].start.line, 1);
        assert_eq!(token_stream.tokens[3].start.column, 8);
        assert_eq!(token_stream.tokens[3].end.line, 1);
        assert_eq!(token_stream.tokens[3].end.column, 8);
        assert_eq!(token_stream.tokens[4].token, Token::IntegerLiteral(5));
        assert_eq!(token_stream.tokens[4].start.line, 1);
        assert_eq!(token_stream.tokens[4].start.column, 10);
        assert_eq!(token_stream.tokens[4].end.line, 1);
        assert_eq!(token_stream.tokens[4].end.column, 10);
        assert_eq!(token_stream.tokens[5].token, Token::Semicolon);
        assert_eq!(token_stream.tokens[5].start.line, 1);
        assert_eq!(token_stream.tokens[5].start.column, 11);
        assert_eq!(token_stream.tokens[5].end.line, 1);
        assert_eq!(token_stream.tokens[5].end.column, 11);
    }

    #[test]
    fn test_tokenizer_multiline() {
        let source = r#"#let x = 5;
#let y = 10; """multi
line""""#;
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 13);
        assert_eq!(token_stream.tokens[0].token, Token::Hash);
        assert_eq!(token_stream.tokens[0].start.line, 1);
        assert_eq!(token_stream.tokens[0].start.column, 1);
        assert_eq!(token_stream.tokens[6].token, Token::Hash);
        assert_eq!(token_stream.tokens[6].start.line, 2);
        assert_eq!(token_stream.tokens[6].start.column, 1);
        assert_eq!(token_stream.tokens[12].token, Token::MultilineStringLiteral);
        assert_eq!(token_stream.tokens[12].start.line, 2);
        assert_eq!(token_stream.tokens[12].start.column, 14);
        assert_eq!(token_stream.tokens[12].end.line, 3);
        assert_eq!(token_stream.tokens[12].end.column, 7);
    }

    #[test]
    fn test_tokenizer_multibyte() {
        let source = "#let 変数 = 5;";
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 6);
        assert_eq!(token_stream.tokens[0].token, Token::Hash);
        assert_eq!(token_stream.tokens[0].start.line, 1);
        assert_eq!(token_stream.tokens[0].start.column, 1);
        assert_eq!(token_stream.tokens[1].token, Token::Identifier);
        assert_eq!(token_stream.tokens[1].start.line, 1);
        assert_eq!(token_stream.tokens[1].start.column, 2);
        assert_eq!(token_stream.tokens[2].token, Token::Identifier);
        assert_eq!(token_stream.tokens[2].start.line, 1);
        assert_eq!(token_stream.tokens[2].start.column, 6); 
        assert_eq!(token_stream.tokens[2].end.line, 1);
        assert_eq!(token_stream.tokens[2].end.column, 7); // "変数" is 2 characters
        assert_eq!(token_stream.tokens[3].token, Token::Assign);
        assert_eq!(token_stream.tokens[3].start.line, 1);
        assert_eq!(token_stream.tokens[3].start.column, 9);
    }
    #[test]
    fn test_tokenizer_all_tokens() {
        let source = r#"
            # $ @ ! ~ % ^^ ^ && & || | == != <= >= < > = => -> ** + - * / ( ) [ ] { } , ; : ... .
            0x1 0b1 0o1 1 0x1.0p0 1.0e0 "string" 'string' """multi\nline""" '''multi\nline''' identifier
        "#;
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 48);
    }
}