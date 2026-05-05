use std::env;
use std::fs;
use hzn_parser::{lexer::Lexer, parser::Parser, renderer::HtmlRenderer};

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: hzn <file.hzn>");
        std::process::exit(1);
    }

    let source = match fs::read_to_string(&args[1]) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Error reading file: {e}");
            std::process::exit(1);
        }
    };

    let tokens = Lexer::new(&source).tokenize();
    let ast = Parser::new(tokens).parse();
    println!("{}", HtmlRenderer::render(&ast));
}