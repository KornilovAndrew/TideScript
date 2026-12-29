use chumsky::prelude::*;
use crate::compiler::ast::{Expr, Stmt};
use crate::compiler::lexer::Token;

pub fn parser() -> impl Parser<Token, Vec<Stmt>, Error = Simple<Token>> + Clone {
    let expr = select! {
        Token::True => Expr::Bool(true),
        Token::False => Expr::Bool(false),
        Token::Number(n) => Expr::Number(n),
        Token::StringLiteral(s) => Expr::String(s),
        Token::Identifier(name) => Expr::Identifier(name),
    };

    let type_parser = just(Token::BoolType).map(|_| "bool".to_string())
        .or(just(Token::UInt32Type).map(|_| "uint32".to_string()))
        .or(just(Token::UInt16Type).map(|_| "uint16".to_string()))
        .or(just(Token::UInt8Type).map(|_| "uint8".to_string()))
        .or(just(Token::UIntType).map(|_| "uint".to_string()))
        .or(just(Token::IntType).map(|_| "int".to_string()))
        .or(just(Token::Int8Type).map(|_| "int8".to_string()))
        .or(just(Token::Int16Type).map(|_| "int16".to_string()))
        .or(just(Token::Int32Type).map(|_| "int32".to_string()));

    let var_decl = type_parser.clone()
        .then(select! { Token::Identifier(name) => name })
        .then_ignore(just(Token::Equals))
        .then(expr.clone())
        .then_ignore(just(Token::Semicolon))
        .map(|((type_name, name), value)| Stmt::VarDecl { type_name, name, value });

    let print_stmt = just(Token::Print)
        .ignore_then(just(Token::LParen))
        .ignore_then(expr)
        .then_ignore(just(Token::RParen))
        .then_ignore(just(Token::Semicolon))
        .map(Stmt::Print);

    var_decl.or(print_stmt).repeated().then_ignore(end())
}