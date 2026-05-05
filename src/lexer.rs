#[derive(Debug, PartialEq, Clone)]
pub enum Token {
    Hash(u8),           // # ## ### up to ######
    Star,               // *
    DoubleStar,         // **
    Backtick,           // `
    TripleBacktick,     // ```
    GreaterThan,        // >
    Dash,               // -
    ListBullet,                 // - (unordered list marker at line start)
    OrderedListMarker(u32),     // N. (ordered list marker at line start)
    LeftBracket,        // [
    RightBracket,       // ]
    LeftParen,          // (
    RightParen,         // )
    Text(String),       // any plain text run
    Newline,            // \n
    BlankLine,          // \n\n (or more)
    ThematicBreak,      // ---
    EOF,
}

impl Token {
    /// Returns the original source text this token was produced from.
    /// Used by the code block parser to reconstruct raw content faithfully.
    pub fn to_source(&self) -> String {
        match self {
            Token::Hash(n)               => "#".repeat(*n as usize),
            Token::Star                  => "*".to_string(),
            Token::DoubleStar            => "**".to_string(),
            Token::Backtick              => "`".to_string(),
            Token::TripleBacktick        => "```".to_string(),
            Token::GreaterThan           => ">".to_string(),
            Token::Dash                  => "-".to_string(),
            Token::ListBullet            => "- ".to_string(),
            Token::OrderedListMarker(n)  => format!("{n}. "),
            Token::LeftBracket           => "[".to_string(),
            Token::RightBracket          => "]".to_string(),
            Token::LeftParen             => "(".to_string(),
            Token::RightParen            => ")".to_string(),
            Token::Text(t)               => t.clone(),
            Token::Newline               => "\n".to_string(),
            Token::BlankLine             => "\n\n".to_string(),
            Token::ThematicBreak         => "---".to_string(),
            Token::EOF                   => String::new(),
        }
    }
}

pub struct Lexer {
    input: Vec<char>,
    pos: usize,
    at_line_start: bool,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            pos: 0,
            at_line_start: true,
        }
    }

    fn peek(&self) -> Option<char> {
        self.input.get(self.pos).copied()
    }

    fn peek_at(&self, offset: usize) -> Option<char> {
        self.input.get(self.pos + offset).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let ch = self.input.get(self.pos).copied();
        self.pos += 1;
        ch
    }

    fn consume_while(&mut self, pred: impl Fn(char) -> bool) -> String {
        let mut result = String::new();
        while let Some(ch) = self.peek() {
            if pred(ch) {
                self.advance();
                result.push(ch);
            } else {
                break;
            }
        }
        result
    }

    // Try to consume an ordered list marker like "1. " or "42. ".
    // Returns the number if matched and advances past the digits, dot, and space.
    // Resets position and returns None if the pattern doesn't match.
    fn try_consume_ordered_marker(&mut self) -> Option<u32> {
        let saved_pos = self.pos;
        let digits = self.consume_while(|c| c.is_ascii_digit());
        if self.peek() == Some('.') && self.peek_at(1) == Some(' ') {
            self.advance(); // consume '.'
            self.advance(); // consume ' '
            return digits.parse().ok();
        }
        self.pos = saved_pos; // no match — backtrack
        None
    }

    pub fn tokenize(&mut self) -> Vec<Token> {
        let mut tokens = Vec::new();
        while let Some(ch) = self.peek() {
            // At line start, check for list markers before normal tokenization.
            // This is how we distinguish "- item" (list bullet) from "-" (dash in text).
            if self.at_line_start {
                if ch == '-' && self.peek_at(1) == Some(' ') {
                    self.advance(); // consume '-'
                    self.advance(); // consume ' '
                    self.at_line_start = false;
                    tokens.push(Token::ListBullet);
                    continue;
                }
                if ch.is_ascii_digit() {
                    if let Some(n) = self.try_consume_ordered_marker() {
                        self.at_line_start = false;
                        tokens.push(Token::OrderedListMarker(n));
                        continue;
                    }
                }
            }

            let token = match ch {
                '#' => {
                    let hashes = self.consume_while(|c| c == '#');
                    let level = hashes.len().min(6) as u8;
                    Token::Hash(level)
                }
                '*' => {
                    self.advance();
                    if self.peek() == Some('*') {
                        self.advance();
                        Token::DoubleStar
                    } else {
                        Token::Star
                    }
                }
                '`' => {
                    self.advance();
                    if self.peek() == Some('`') && self.peek_at(1) == Some('`') {
                        self.advance();
                        self.advance();
                        Token::TripleBacktick
                    } else {
                        Token::Backtick
                    }
                }
                '>' => { self.advance(); Token::GreaterThan }
                '[' => { self.advance(); Token::LeftBracket }
                ']' => { self.advance(); Token::RightBracket }
                '(' => { self.advance(); Token::LeftParen }
                ')' => { self.advance(); Token::RightParen }
                '-' => {
                    self.advance();
                    // Peek ahead: is this a thematic break "---"?
                    if self.peek() == Some('-') && self.peek_at(1) == Some('-') {
                        self.advance(); self.advance();
                        Token::ThematicBreak
                    } else {
                        Token::Dash
                    }
                }
                '\n' => {
                    self.advance();
                    if self.peek() == Some('\n') {
                        self.consume_while(|c| c == '\n');
                        Token::BlankLine
                    } else {
                        Token::Newline
                    }
                }
                _ => {
                    // Accumulate a run of plain text (anything not a special char)
                    let text = self.consume_while(|c| !matches!(c, '#' | '*' | '`' | '>' | '[' | ']' | '(' | ')' | '-' | '\n'));
                    Token::Text(text)
                }
            };
            // After a newline token the next character is at the start of a new line
            self.at_line_start = matches!(token, Token::Newline | Token::BlankLine);
            tokens.push(token);
        }
        tokens.push(Token::EOF);
        tokens
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_heading_tokens() {
        let mut lexer = Lexer::new("## Hello");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0], Token::Hash(2));
        assert_eq!(tokens[1], Token::Text(" Hello".to_string()));
        assert_eq!(tokens[2], Token::EOF);
    }

    #[test]
    fn test_bold_tokens() {
        let mut lexer = Lexer::new("**bold**");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0], Token::DoubleStar);
        assert_eq!(tokens[1], Token::Text("bold".to_string()));
        assert_eq!(tokens[2], Token::DoubleStar);
    }

    #[test]
    fn test_unordered_list_tokens() {
        let mut lexer = Lexer::new("- foo\n- bar");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0], Token::ListBullet);
        assert_eq!(tokens[1], Token::Text("foo".to_string()));
        assert_eq!(tokens[2], Token::Newline);
        assert_eq!(tokens[3], Token::ListBullet);
        assert_eq!(tokens[4], Token::Text("bar".to_string()));
    }

    #[test]
    fn test_ordered_list_tokens() {
        let mut lexer = Lexer::new("1. first\n2. second");
        let tokens = lexer.tokenize();
        assert_eq!(tokens[0], Token::OrderedListMarker(1));
        assert_eq!(tokens[1], Token::Text("first".to_string()));
        assert_eq!(tokens[2], Token::Newline);
        assert_eq!(tokens[3], Token::OrderedListMarker(2));
        assert_eq!(tokens[4], Token::Text("second".to_string()));
    }

    #[test]
    fn test_dash_not_at_line_start_is_not_bullet() {
        // A dash in the middle of text should not become ListBullet
        let mut lexer = Lexer::new("foo - bar");
        let tokens = lexer.tokenize();
        // "foo " then "-" then " bar"
        assert!(tokens.iter().all(|t| !matches!(t, Token::ListBullet)));
    }
}