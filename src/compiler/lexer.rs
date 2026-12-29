use logos::Logos;

#[derive(Logos, Debug, PartialEq, Clone, Hash, Eq)]
pub enum Token {
    #[token("print")]
    Print,

    // Types
    #[token("bool")]
    BoolType,
    #[token("uint32")]
    UInt32Type,
    #[token("uint16")]
    UInt16Type,
    #[token("uint8")]
    UInt8Type,
    #[token("uint")]
    UIntType,
    #[token("int32")]
    Int32Type,
    #[token("int16")]
    Int16Type,
    #[token("int8")]
    Int8Type,
    #[token("int")]
    IntType,

    #[token("true")]
    True,
    #[token("false")]
    False,

    // Symbols
    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token(";")]
    Semicolon,
    #[token("=")]
    Equals,

    #[regex(r"-?[0-9]+", |lex| lex.slice().parse::<i64>().ok())]
    Number(i64),

    #[regex(r#""([^"\\]|\\.)*""#, |lex| {
        let s = lex.slice();
        Some(s[1..s.len()-1].to_string())
    })]
    StringLiteral(String),

    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Identifier(String),

    #[regex(r"[ \t\n\r\f]+", logos::skip)]
    Whitespace,
}