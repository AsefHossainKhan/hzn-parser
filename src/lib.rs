pub mod ast;
pub mod lexer;
pub mod parser;
pub mod renderer;

use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn parse_to_html(input: &str) -> String {
    let tokens = lexer::Lexer::new(input).tokenize();
    let ast = parser::Parser::new(tokens).parse();
    renderer::HtmlRenderer::render(&ast)
}