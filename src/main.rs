use std::env;

use crate::tokenizer::tokenize_blocks;

// Convert Markdown to Docx, Txt and Html
// And then use cli
pub mod file;
pub mod parser;
pub mod tokenizer;

fn main() {
    println!(
        "Current working directory: {}",
        env::current_dir().unwrap().display()
    );
    let tokens = tokenize_blocks("test.md");
    let parsed = parser::parse(&tokens);

    println!("{}", parsed);
}
