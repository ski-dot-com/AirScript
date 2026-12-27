use air_script::{TokenStream, parse, Interpreter};
use rustyline::{Result, Editor, error::ReadlineError};
use std::borrow::Cow;
use rustyline::highlight::{CmdKind, Highlighter};
use rustyline::validate::{MatchingBracketValidator, Validator, ValidationContext, ValidationResult};
use rustyline::{Completer, Helper, Hinter};

#[derive(Helper, Completer, Hinter, Default)]
struct ReplHelper {
    validator: MatchingBracketValidator,
}

impl Validator for ReplHelper {
    fn validate(&self, ctx: &mut ValidationContext) -> rustyline::Result<ValidationResult> {
        self.validator.validate(ctx)
    }
}

impl Highlighter for ReplHelper {
    fn highlight<'l>(&self, line: &'l str, _pos: usize) -> Cow<'l, str> {
        if line.contains('\n') {
            Cow::Owned(line.replace('\n', "\n... "))
        } else {
            Cow::Borrowed(line)
        }
    }

    fn highlight_char(&self, line: &str, _pos: usize, kind: CmdKind) -> bool {
        kind != CmdKind::MoveCursor && line.contains('\n')
    }
}

fn main() -> Result<()> {
    let mut rl = Editor::new()?;
    rl.set_helper(Some(ReplHelper::default()));
    if rl.load_history("history,txt").is_err() {
        println!("履歴がみつかりませんでした。")
    }
    loop {
        match  rl.readline(">>> ") {
            Ok(code) => {
                match TokenStream::tokenize(&code) {
                    Ok(mut ts) => {
                        match parse(&mut ts) {
                            Ok(ast) => {
                                let mut interpreter = Interpreter::new();
                                match interpreter.interpret(ast) {
                                    Ok(result) => {
                                        println!("Result: {}", result);
                                    },
                                    Err(e) => {
                                        eprintln!("Runtime Error: {}", e);
                                    }
                                }
                            },
                            Err(e) => {
                                eprintln!("Parse Error: {}", e);
                            }
                        }
                    },
                    Err(e) => {
                        eprintln!("Error: {}", e);
                    }
                }
            },
            Err(ReadlineError::Eof) => {
                println!("EOF");
                break;
            },
            Err(ReadlineError::Interrupted) => {
                println!("Interrupted");
                break;
            }
            Err(e) => {
                eprintln!("Error: {}", e);
                break;
            }
        }
    }
    Ok(())
}
