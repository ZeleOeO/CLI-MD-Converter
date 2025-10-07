use crate::file::read_file;
use regex::Regex;
use std::io::BufRead;

enum TokenType {
    HeaderToken { level: i32 },
    ListToken,
    ParagraphToken,
    BlankToken,
    InlineItalicToken,
    InlineBoldToken,
    InlineCodeToken,
    InlineTextToken,
}

struct Token {
    content: String,
    token_type: TokenType,
}

fn tokenize_blocks(file_name: &str) -> Vec<Token> {
    let reader = read_file(file_name);
    let mut tokens: Vec<Token> = Vec::new();

    for line in reader.lines().into_iter() {
        let line: String = line.unwrap_or("".to_string()).trim().to_string();

        //Parse
        if line.starts_with("#") {
            let level: Vec<&str> = line.split_terminator(" ").collect();

            let token: Token = Token {
                content: level[0].to_string(),
                token_type: TokenType::HeaderToken {
                    level: level[0].len() as i32,
                },
            };
            tokens.push(token);
        } else if line.starts_with("- ") {
            let token: Token = Token {
                content: line.strip_prefix("- ").unwrap().to_string(),
                token_type: TokenType::ListToken,
            };
            tokens.push(token);
        } else if line.eq_ignore_ascii_case(" ") {
            let token: Token = Token {
                content: line,
                token_type: TokenType::BlankToken,
            };
            tokens.push(token);
        } else {
            let token: Token = Token {
                content: line,
                token_type: TokenType::ParagraphToken,
            };
            tokens.push(token);
        }
    }
    tokens
}

fn tokenize_inline(file_name: &str) -> Vec<Token> {
    let reader = read_file(file_name);
    let mut tokens: Vec<Token> = Vec::new();
    let re = Regex::new(r"(\*\*.*?\*\*|\*.*?\*|`.*?`|[^*`]+)").unwrap();

    for line in reader.lines().into_iter() {
        let line: String = line.unwrap_or("".to_string()).trim().to_string();
        for cap in re.captures_iter(&line) {
            let cap = cap.get(0).unwrap().as_str();
            if cap.starts_with("*") && cap.ends_with("*") {
                let token: Token = Token {
                    content: cap
                        .strip_prefix("*")
                        .unwrap()
                        .strip_suffix("*")
                        .unwrap()
                        .to_string(),
                    token_type: TokenType::InlineItalicToken,
                };
                tokens.push(token);
            } else if cap.starts_with("**") && cap.ends_with("**") {
                let token: Token = Token {
                    content: cap
                        .strip_prefix("**")
                        .unwrap()
                        .strip_suffix("**")
                        .unwrap()
                        .to_string(),
                    token_type: TokenType::InlineBoldToken,
                };
                tokens.push(token);
            } else if cap.starts_with("`") && cap.ends_with("`") {
                let token: Token = Token {
                    content: cap
                        .strip_prefix("`")
                        .unwrap()
                        .strip_suffix("`")
                        .unwrap()
                        .to_string(),
                    token_type: TokenType::InlineBoldToken,
                };
                tokens.push(token);
            } else {
                let token: Token = Token {
                    content: cap.to_string(),
                    token_type: TokenType::InlineTextToken,
                };
                tokens.push(token);
            }
        }
    }

    tokens
}
