use crate::ast::AstNode;

pub struct HtmlRenderer;

impl HtmlRenderer {
    pub fn render(node: &AstNode) -> String {
        match node {
            AstNode::Document(children) => {
                children.iter().map(Self::render).collect::<Vec<_>>().join("\n")
            }
            AstNode::Heading { level, children } => {
                let inner = Self::render_inline(children);
                format!("<h{level}>{inner}</h{level}>")
            }
            AstNode::Paragraph(children) => {
                format!("<p>{}</p>", Self::render_inline(children))
            }
            AstNode::Bold(children) => {
                format!("<strong>{}</strong>", Self::render_inline(children))
            }
            AstNode::Italic(children) => {
                format!("<em>{}</em>", Self::render_inline(children))
            }
            AstNode::InlineCode(s) => format!("<code>{}</code>", Self::escape(s)),
            AstNode::CodeBlock { lang, content } => {
                let class = lang.as_deref()
                    .map(|l| format!(" class=\"language-{l}\""))
                    .unwrap_or_default();
                format!("<pre><code{class}>{}</code></pre>", Self::escape(content))
            }
            AstNode::Link { text, url } => {
                format!("<a href=\"{}\">{}</a>", Self::escape(url), Self::render_inline(text))
            }
            AstNode::Text(s) => Self::escape(s),
            AstNode::ThematicBreak => "<hr />".to_string(),
            AstNode::BlockQuote(children) => {
                let inner = children.iter().map(Self::render).collect::<Vec<_>>().join("\n");
                format!("<blockquote>{inner}</blockquote>")
            }
            AstNode::List { ordered, items } => {
                let tag = if *ordered { "ol" } else { "ul" };
                let inner = items.iter().map(Self::render).collect::<Vec<_>>().join("\n");
                format!("<{tag}>{inner}</{tag}>")
            }
            AstNode::ListItem(children) => {
                format!("<li>{}</li>", Self::render_inline(children))
            }
        }
    }

    fn render_inline(children: &[AstNode]) -> String {
        children.iter().map(Self::render).collect::<String>()
    }

    fn escape(s: &str) -> String {
        s.replace('&', "&amp;")
         .replace('<', "&lt;")
         .replace('>', "&gt;")
         .replace('"', "&quot;")
    }
}