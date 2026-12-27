use std::{fmt::Display, rc::Rc, result::Result};

use logos::{Logos, Skip};

#[derive(Logos, Debug, PartialEq, Clone)]
#[logos(skip r"[ \t\f]+")]
#[logos(extras = Extras, error=String)]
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
    #[regex(r#""([^"\\\n]|\\[^\n])*""#, string_literal_callback)]
    #[regex(r#"'([^'\\\n]|\\[^\n])*'"#, string_literal_callback)]
    StringLiteral(String),
    #[regex(r#""""([^\\]|\\)*?""""#, multiline_string_literal_callback)]
    #[regex(r#"'''([^\\]|\\)*?'''"#, multiline_string_literal_callback)]
    MultilineStringLiteral(String),
    #[regex(r"[\p{alpha}_][\p{alpha}\p{N}_]*", |x| x.slice().to_string())]
    Identifier(String),
    #[regex(r"\r?\n", newline_callback)]
    Newline,
    EOF,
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
fn multiline_string_literal_callback(lexer: &mut logos::Lexer<Token>) -> Result<String, String> {
    let src = &lexer.source()[lexer.span().start..lexer.span().end];
    if let Some(last_newline) = src.rfind('\n') {
        lexer.extras = Extras {
            line: lexer.extras.line + src.matches('\n').count(),
            last_newline_index: last_newline + lexer.span().start + 1,
            old_line: lexer.extras.line,
            old_last_newline_index: lexer.extras.last_newline_index
        }; // (lexer.extras.0 + src.matches('\n').count(), last_newline + 1)
    }
    let unescaped = string_literal_unescape(&src[3..src.len() - 3])?;
    Ok(unescaped)
}
fn string_literal_callback(lexer: &mut logos::Lexer<Token>) -> Result<String, String> {
    let src = &lexer.source()[lexer.span().start..lexer.span().end];
    let unescaped = string_literal_unescape(&src[1..src.len() - 1])?;
    Ok(unescaped)
}
pub const ESCAPE_SEQUENCES_FOR_DISPLAY: &[(char, char)] = &[
    ('n', '\n'),
    ('r', '\r'),
    ('t', '\t'),
    ('a', '\x07'),
    ('b', '\x08'),
    ('e', '\x1B'),
    ('f', '\x0C'),
    ('v', '\x0B'),
    ('0', '\0'),
    ('\\', '\\'),
    ('"', '"'),
];

fn string_literal_unescape(s: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(escaped) = chars.next() {
                match escaped {
                    'x' => {
                        let hex_digits: String = chars.by_ref().take(2).collect();
                        if hex_digits.len() == 2 {
                            if let Ok(value) = u8::from_str_radix(&hex_digits, 16) {
                                result.push(value as char);
                            } else {
                                return Err(format!("「\\x{}」は16進数エスケープシーケンスとして無効です。「{}」を16進数として解釈できません。", hex_digits, hex_digits));
                            }
                        } else {
                            return Err(format!("「\\x{}」は16進数エスケープシーケンスとして無効です。後ろに2桁の16進数が必要です。", hex_digits));
                        }
                    },
                    'u' => {
                        let hex_digits: String = chars.by_ref().take(4).collect();
                        if hex_digits.len() == 4 {
                            if let Ok(value) = u16::from_str_radix(&hex_digits, 16) {
                                if let Some(ch) = std::char::from_u32(value as u32) {
                                    result.push(ch);
                                } else {
                                    return Err(format!("「\\u{}」はUnicodeエスケープシーケンスとして無効です。「{}」は有効なUnicodeスカラー値ではありません。", hex_digits, value));
                                }
                            } else {
                                return Err(format!("「\\u{}」はUnicodeエスケープシーケンスとして無効です。「{}」を16進数として解釈できません。", hex_digits, hex_digits));
                            }
                        } else {
                            return Err(format!("「\\u{}」はUnicodeエスケープシーケンスとして無効です。後ろに4桁の16進数が必要です。", hex_digits));
                        }
                    },
                    'U' => {
                        let hex_digits: String = chars.by_ref().take(8).collect();
                        if hex_digits.len() == 8 {
                            if let Ok(value) = u32::from_str_radix(&hex_digits, 16) {
                                if let Some(ch) = std::char::from_u32(value) {
                                    result.push(ch);
                                } else {
                                    return Err(format!("「\\U{}」はUnicodeエスケープシーケンスとして無効です。「{}」は有効なUnicodeスカラー値ではありません。", hex_digits, value));
                                }
                            } else {
                                return Err(format!("「\\U{}」はUnicodeエスケープシーケンスとして無効です。「{}」を16進数として解釈できません。", hex_digits, hex_digits));
                            }
                        } else {
                            return Err(format!("「\\U{}」はUnicodeエスケープシーケンスとして無効です。後ろに8桁の16進数が必要です。", hex_digits));
                        }
                    },
                    '\'' => result.push('\''),
                    c => {
                        if let Some((_, replacement)) = ESCAPE_SEQUENCES_FOR_DISPLAY.iter().find(|(seq, _)| *seq == c) {
                            result.push(*replacement);
                        } else {
                            return Err(format!("「\\{}」は無効なエスケープシーケンスです。", c));
                        }
                    }
                }
            } else {
                return Err("「\\」の後ろにエスケープ文字が必要です。".to_string());
            }
        } else {
            result.push(c);
        }
    }
    Ok(result)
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
impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({}, {})", self.line, self.column)
    }
}
#[derive(Clone)]
pub struct TokenItem {
    pub token: Token,
    pub start: Position,
    pub end: Position,
    pub string: String,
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
                    let start_line = if matches!(token, Token::MultilineStringLiteral(_)) {
                        lexer.extras.old_line
                    } else {
                        lexer.extras.line
                    };
                    let span = lexer.span();
                    let start_column = source[(if matches!(token, Token::MultilineStringLiteral(_)) {
                        lexer.extras.old_last_newline_index
                    } else {
                        lexer.extras.last_newline_index
                    })..span.start].chars().count()+1;
                    let end_column = source[lexer.extras.last_newline_index..span.end].chars().count();
                    tokens.push(TokenItem {
                        token,
                        start: Position { line: start_line, column: start_column },
                        end: Position { line: lexer.extras.line, column: end_column },
                        string: source[span.start..span.end].to_string(),
                    });
                }
                Err(value) => {
                    let line = lexer.extras.line;
                    let column = source[lexer.extras.last_newline_index..lexer.span().start].chars().count()+1;
                    Err(format!(
                        "({}行目, {}列目): {}",
                        line,
                        column,
                        value
                    ))?;
                }
            }
        }
        tokens.push(TokenItem {
            token: Token::EOF,
            start: Position { line: lexer.extras.line, column: source[lexer.extras.last_newline_index..].chars().count()+1 },
            end: Position { line: lexer.extras.line, column: source[lexer.extras.last_newline_index..].chars().count()+1 },
            string: "".to_string(),
        });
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
    pub fn has_cur_or_after(&self, token: &Token) -> bool {
        self.tokens[self.position..].iter().any(|t| &t.token == token)
    }
    pub fn new(tokens: Vec<TokenItem>) -> Self {
        TokenStream { tokens: Rc::new(tokens), position: 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tokenizer_simple() {
        let source = "#let x = 5;";
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 7);
        assert_eq!(token_stream.tokens[0].token, Token::Hash);
        assert_eq!(token_stream.tokens[0].start.line, 1);
        assert_eq!(token_stream.tokens[0].start.column, 1);
        assert_eq!(token_stream.tokens[0].end.line, 1);
        assert_eq!(token_stream.tokens[0].end.column, 1);
        assert_eq!(token_stream.tokens[1].token, Token::Identifier("let".to_string()));
        assert_eq!(token_stream.tokens[1].start.line, 1);
        assert_eq!(token_stream.tokens[1].start.column, 2);
        assert_eq!(token_stream.tokens[1].end.line, 1);
        assert_eq!(token_stream.tokens[1].end.column, 4);
        assert_eq!(token_stream.tokens[2].token, Token::Identifier("x".to_string()));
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
        assert_eq!(token_stream.tokens[6].token, Token::EOF);
        assert_eq!(token_stream.tokens[6].start.line, 1);
        assert_eq!(token_stream.tokens[6].start.column, 12);
        assert_eq!(token_stream.tokens[6].end.line, 1);
        assert_eq!(token_stream.tokens[6].end.column, 12);
    }

    #[test]
    fn test_tokenizer_multiline() {
        let source = r#"#let x = 5;
#let y = 10; """multi
line""""#;
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 14);
        assert_eq!(token_stream.tokens[0].token, Token::Hash);
        assert_eq!(token_stream.tokens[0].start.line, 1);
        assert_eq!(token_stream.tokens[0].start.column, 1);
        assert_eq!(token_stream.tokens[6].token, Token::Hash);
        assert_eq!(token_stream.tokens[6].start.line, 2);
        assert_eq!(token_stream.tokens[6].start.column, 1);
        assert_eq!(token_stream.tokens[12].token, Token::MultilineStringLiteral("multi\nline".to_string()));
        assert_eq!(token_stream.tokens[12].start.line, 2);
        assert_eq!(token_stream.tokens[12].start.column, 14);
        assert_eq!(token_stream.tokens[12].end.line, 3);
        assert_eq!(token_stream.tokens[12].end.column, 7);
    }

    #[test]
    fn test_tokenizer_multibyte() {
        let source = "#let 変数 = 5;";
        let token_stream = TokenStream::tokenize(source).unwrap();
        assert_eq!(token_stream.tokens.len(), 7);
        assert_eq!(token_stream.tokens[0].token, Token::Hash);
        assert_eq!(token_stream.tokens[0].start.line, 1);
        assert_eq!(token_stream.tokens[0].start.column, 1);
        assert_eq!(token_stream.tokens[1].token, Token::Identifier("let".to_string()));
        assert_eq!(token_stream.tokens[1].start.line, 1);
        assert_eq!(token_stream.tokens[1].start.column, 2);
        assert_eq!(token_stream.tokens[2].token, Token::Identifier("変数".to_string()));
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
        assert_eq!(token_stream.tokens.len(), 50);
    }
}