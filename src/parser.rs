use core::fmt;

use crate::tokenizer::{self, Token, TokenType, tokenize_blocks};

#[derive(Debug, Clone, PartialEq)]
pub struct HTMLNode {
    html_type: String,
    level: Option<i32>,
    children: Option<Vec<HTMLNode>>,
    content: Option<String>,
}

impl HTMLNode {
    pub fn new() -> Self {
        Self {
            html_type: TokenType::DocumentToken.to_string(),
            level: None,
            children: Some(Vec::new()),
            content: None,
        }
    }
}

impl fmt::Display for HTMLNode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(level) = self.level {
            write!(f, "<{}{}>", self.html_type, level)?;
        } else {
            write!(f, "<{}>", self.html_type)?;
        }

        // Content
        if let Some(content) = &self.content {
            write!(f, "{}", content)?;
        }

        // Children
        if let Some(children) = &self.children {
            for child in children {
                write!(f, "{}", child)?;
            }
        }

        // Closing tag
        if let Some(level) = self.level {
            write!(f, "</{}{}>", self.html_type, level)
        } else {
            write!(f, "</{}>", self.html_type)
        }
    }
}

pub fn parse(tokens: &Vec<Token>) -> HTMLNode {
    let mut root = HTMLNode::new();

    for token in tokens.iter() {
        match token.token_type {
            TokenType::DocumentToken => {}

            TokenType::ListToken => {}

            TokenType::ParagraphToken => {
                let mut node: HTMLNode = HTMLNode {
                    html_type: token.token_type.to_string(),
                    level: None,
                    children: None,
                    content: None,
                };
                node.children = Some(parse_inline(&token.content));
                if let Some(children) = root.children.as_mut() {
                    children.push(node);
                }
            }

            TokenType::BlankToken => {
                let mut node: HTMLNode = HTMLNode {
                    html_type: token.token_type.to_string(),
                    level: None,
                    children: None,
                    content: None,
                };
                node.children = Some(parse_inline(&token.content));
                if let Some(children) = root.children.as_mut() {
                    children.push(node);
                }
            }

            TokenType::HeaderToken { level } => {
                let mut node: HTMLNode = HTMLNode {
                    html_type: token.token_type.to_string(),
                    level: Some(level as i32),
                    children: None,
                    content: None,
                };
                node.children = Some(parse_inline(&token.content));

                if let Some(children) = root.children.as_mut() {
                    children.push(node);
                }
            }

            TokenType::BlockQuoteToken { .. } => {}

            TokenType::InlineBoldToken => {
                let mut node = parse_inline(&token.content);
                if let Some(children) = root.children.as_mut() {
                    children.append(node.as_mut());
                }
            }

            TokenType::InlineCodeToken => {
                let mut node = parse_inline(&token.content);
                if let Some(children) = root.children.as_mut() {
                    children.append(node.as_mut());
                }
            }

            TokenType::InlineTextToken => {
                let mut node = parse_inline(&token.content);
                if let Some(children) = root.children.as_mut() {
                    children.append(node.as_mut());
                }
            }

            TokenType::InlineItalicToken => {
                let mut node = parse_inline(&token.content);
                if let Some(children) = root.children.as_mut() {
                    children.append(node.as_mut());
                }
            }
        }
    }

    root
}

fn parse_inline(text: &str) -> Vec<HTMLNode> {
    let tokens: Vec<Token> = tokenizer::tokenize_inline(text);
    let mut nodes: Vec<HTMLNode> = Vec::new();

    for token in tokens.into_iter() {
        nodes.push(HTMLNode {
            html_type: token.token_type.to_string(),
            children: None,
            content: Some(token.content),
            level: None,
        });
    }
    nodes
}
