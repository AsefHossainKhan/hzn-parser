use crate::ast::AstNode;
use crate::lexer::Token;

#[derive(Debug)]
pub enum ParseError {
    UnexpectedToken(Token),
    UnexpectedEof,
}

pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or(&Token::EOF)
    }

    fn advance(&mut self) -> &Token {
        let tok = &self.tokens[self.pos];
        if self.pos < self.tokens.len() - 1 {
            self.pos += 1;
        }
        tok
    }

    fn skip_newlines(&mut self) {
        while matches!(self.peek(), Token::Newline | Token::BlankLine) {
            self.advance();
        }
    }

    pub fn parse(&mut self) -> AstNode {
        let mut blocks = Vec::new();
        self.skip_newlines();
        while !matches!(self.peek(), Token::EOF) {
            let block = self.parse_block();
            blocks.push(block);
            self.skip_newlines();
        }
        AstNode::Document(blocks)
    }

    fn parse_block(&mut self) -> AstNode {
        match self.peek() {
            Token::Hash(_) => self.parse_heading(),
            Token::TripleBacktick => self.parse_code_block(),
            Token::GreaterThan => self.parse_blockquote(),
            Token::ThematicBreak => { self.advance(); AstNode::ThematicBreak }
            Token::ListBullet => self.parse_list(false),
            Token::OrderedListMarker(_) => self.parse_list(true),
            _ => self.parse_paragraph(),
        }
    }

    fn parse_heading(&mut self) -> AstNode {
        let level = match self.advance() {
            Token::Hash(n) => *n,
            _ => 1,
        };
        // Strict rule: must have a space after the hashes — consume leading space from text
        let children = self.parse_inline_until_newline();
        AstNode::Heading { level, children }
    }

    fn parse_code_block(&mut self) -> AstNode {
        self.advance(); // consume ```
        // Optional language hint on same line
        let lang = match self.peek() {
            Token::Text(t) => {
                let l = t.trim().to_string();
                self.advance();
                if l.is_empty() { None } else { Some(l) }
            }
            _ => None,
        };
        // Skip newline after opening ```
        if matches!(self.peek(), Token::Newline) { self.advance(); }
        // Accumulate content until closing ```.
        // We use to_source() on every token so punctuation like ( ) [ ] etc.
        // is reconstructed as literal characters rather than debug names.
        let mut content = String::new();
        while !matches!(self.peek(), Token::TripleBacktick | Token::EOF) {
            content.push_str(&self.advance().to_source());
        }
        if matches!(self.peek(), Token::TripleBacktick) { self.advance(); } // consume closing ```
        AstNode::CodeBlock { lang, content }
    }

    fn parse_blockquote(&mut self) -> AstNode {
        let mut children = Vec::new();
        while matches!(self.peek(), Token::GreaterThan) {
            self.advance(); // consume >
            let inline = self.parse_inline_until_newline();
            children.push(AstNode::Paragraph(inline));
            if matches!(self.peek(), Token::Newline) { self.advance(); }
        }
        AstNode::BlockQuote(children)
    }

    // Collects consecutive list items of the same type (ordered or unordered).
    // A blank line or a different block element ends the list.
    fn parse_list(&mut self, ordered: bool) -> AstNode {
        let mut items = Vec::new();
        loop {
            match self.peek() {
                Token::ListBullet if !ordered => {
                    self.advance(); // consume the bullet marker
                    let children = self.parse_inline_until_newline();
                    items.push(AstNode::ListItem(children));
                    if matches!(self.peek(), Token::Newline) { self.advance(); }
                }
                Token::OrderedListMarker(_) if ordered => {
                    self.advance(); // consume the numbered marker (number itself is discarded)
                    let children = self.parse_inline_until_newline();
                    items.push(AstNode::ListItem(children));
                    if matches!(self.peek(), Token::Newline) { self.advance(); }
                }
                _ => break,
            }
        }
        AstNode::List { ordered, items }
    }

    fn parse_paragraph(&mut self) -> AstNode {
        AstNode::Paragraph(self.parse_inline_until_newline())
    }

    fn parse_inline_until_newline(&mut self) -> Vec<AstNode> {
        let mut nodes = Vec::new();
        loop {
            match self.peek() {
                Token::EOF | Token::Newline | Token::BlankLine => break,
                Token::DoubleStar => {
                    self.advance();
                    let inner = self.parse_inline_until(Token::DoubleStar);
                    nodes.push(AstNode::Bold(inner));
                }
                Token::Star => {
                    self.advance();
                    let inner = self.parse_inline_until(Token::Star);
                    nodes.push(AstNode::Italic(inner));
                }
                Token::Backtick => {
                    self.advance();
                    let code = self.parse_inline_until(Token::Backtick);
                    let text = code.into_iter().map(|n| match n {
                        AstNode::Text(t) => t,
                        _ => String::new(),
                    }).collect::<String>();
                    nodes.push(AstNode::InlineCode(text));
                }
                Token::LeftBracket => {
                    if let Some(link) = self.parse_link() {
                        nodes.push(link);
                    }
                }
                Token::Text(_) => {
                    if let Token::Text(t) = self.advance() {
                        nodes.push(AstNode::Text(t.to_string()));
                    }
                }
                _ => { self.advance(); }
            }
        }
        nodes
    }

    fn parse_inline_until(&mut self, end: Token) -> Vec<AstNode> {
        let mut nodes = Vec::new();
        loop {
            if self.peek() == &end || matches!(self.peek(), Token::EOF | Token::Newline) {
                if self.peek() == &end { self.advance(); }
                break;
            }
            if let Token::Text(_) = self.peek() {
                if let Token::Text(t) = self.advance() {
                    nodes.push(AstNode::Text(t.to_string()));
                }
            } else {
                self.advance();
            }
        }
        nodes
    }

    fn parse_link(&mut self) -> Option<AstNode> {
        self.advance(); // consume [
        let text = self.parse_inline_until(Token::RightBracket);
        if !matches!(self.peek(), Token::LeftParen) {
            return None;
        }
        self.advance(); // consume (
        let url = match self.advance() {
            Token::Text(t) => t.to_string(),
            _ => return None,
        };
        if matches!(self.peek(), Token::RightParen) { self.advance(); }
        Some(AstNode::Link { text, url })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::Lexer;

    #[test]
    fn test_parse_heading() {
        let mut lexer = Lexer::new("## Hello world");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse();
        assert_eq!(
            ast,
            AstNode::Document(vec![
                AstNode::Heading {
                    level: 2,
                    children: vec![AstNode::Text(" Hello world".to_string())]
                }
            ])
        );
    }

    #[test]
    fn test_parse_unordered_list() {
        let mut lexer = Lexer::new("- foo\n- bar");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse();
        assert_eq!(
            ast,
            AstNode::Document(vec![
                AstNode::List {
                    ordered: false,
                    items: vec![
                        AstNode::ListItem(vec![AstNode::Text("foo".to_string())]),
                        AstNode::ListItem(vec![AstNode::Text("bar".to_string())]),
                    ]
                }
            ])
        );
    }

    #[test]
    fn test_parse_ordered_list() {
        let mut lexer = Lexer::new("1. first\n2. second");
        let tokens = lexer.tokenize();
        let mut parser = Parser::new(tokens);
        let ast = parser.parse();
        assert_eq!(
            ast,
            AstNode::Document(vec![
                AstNode::List {
                    ordered: true,
                    items: vec![
                        AstNode::ListItem(vec![AstNode::Text("first".to_string())]),
                        AstNode::ListItem(vec![AstNode::Text("second".to_string())]),
                    ]
                }
            ])
        );
    }
}