use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone, Hash, Eq)]
pub enum Token {
    #[token("print")]
    Print,

    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token(";")]
    Semicolon,

    #[regex(r#""([^"\\]|\\.)*""#, |lex| {
        let s = lex.slice();
        Some(s[1..s.len()-1].to_string())
    })]
    StringLiteral(String),

    #[regex(r"[ \t\n\r\f]+", logos::skip)]
    Whitespace,
}