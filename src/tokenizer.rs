use crate::file::read_file;
use core::fmt;
use regex::Regex;
use std::io::BufRead;

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    DocumentToken,
    HeaderToken { level: i32 },
    ListToken,
    ParagraphToken,
    BlankToken,
    BlockQuoteToken { depth: usize },
    InlineItalicToken,
    InlineBoldToken,
    InlineCodeToken,
    InlineTextToken,
}

impl fmt::Display for TokenType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            TokenType::DocumentToken => write!(f, "document"),
            TokenType::HeaderToken { level: _ } => write!(f, "h"),
            TokenType::ListToken => write!(f, "list_item"),
            TokenType::ParagraphToken => write!(f, "p"),
            TokenType::BlankToken => write!(f, ""),
            TokenType::InlineItalicToken => write!(f, "i"),
            TokenType::InlineBoldToken => write!(f, "b"),
            TokenType::InlineCodeToken => write!(f, "code"),
            TokenType::InlineTextToken => write!(f, "text"),
            TokenType::BlockQuoteToken { depth: _ } => write!(f, "blockquote"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub content: String,
    pub token_type: TokenType,
}

pub fn tokenize_blocks(file_name: &str) -> Vec<Token> {
    let reader = read_file(file_name);
    let mut tokens: Vec<Token> = Vec::new();

    for line in reader.lines().into_iter() {
        let line: String = line.unwrap_or("".to_string()).trim().to_string();

        //Parse
        if line.starts_with("#") {
            let level: Vec<&str> = line.split_terminator(" ").collect();

            let token: Token = Token {
                content: level[1..].join(" "),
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
        } else if line.starts_with(">") {
            let re = Regex::new(r"^(>+)\s?(.*)").unwrap();
            if let Some(caps) = re.captures(&line) {
                let depth = caps.get(1).unwrap().as_str().len();
                let content = caps.get(2).unwrap().as_str().trim().to_string();

                let token: Token = Token {
                    content,
                    token_type: TokenType::BlockQuoteToken { depth },
                };
                tokens.push(token);
            }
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

pub fn tokenize_inline(file_name: &str) -> Vec<Token> {
    let reader = file_name;
    let mut tokens: Vec<Token> = Vec::new();
    let re = Regex::new(r"(\*\*.*?\*\*|\*.*?\*|`.*?`|[^*`]+)").unwrap();

    for line in reader.lines().into_iter() {
        let line: String = line.trim().to_string();
        for cap in re.captures_iter(&line) {
            let cap = cap.get(0).unwrap().as_str();
            if cap.starts_with("**") && cap.ends_with("**") {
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
            } else if cap.starts_with("*") && cap.ends_with("*") {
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
            } else if cap.starts_with("`") && cap.ends_with("`") {
                let token: Token = Token {
                    content: cap
                        .strip_prefix("`")
                        .unwrap()
                        .strip_suffix("`")
                        .unwrap()
                        .to_string(),
                    token_type: TokenType::InlineCodeToken,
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
