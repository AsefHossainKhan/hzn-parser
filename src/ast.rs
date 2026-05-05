#[derive(Debug, PartialEq)]
pub enum AstNode {
    Document(Vec<AstNode>),

    // Block elements
    Heading { level: u8, children: Vec<AstNode> },
    Paragraph(Vec<AstNode>),
    CodeBlock { lang: Option<String>, content: String },
    BlockQuote(Vec<AstNode>),
    ThematicBreak,
    List { ordered: bool, items: Vec<AstNode> },
    ListItem(Vec<AstNode>),

    // Inline elements
    Text(String),
    Bold(Vec<AstNode>),
    Italic(Vec<AstNode>),
    InlineCode(String),
    Link { text: Vec<AstNode>, url: String },
}