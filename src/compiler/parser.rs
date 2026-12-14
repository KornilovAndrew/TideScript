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

    let var_decl = just(Token::BoolType).or(just(Token::IntType))
        .ignore_then(select! { Token::Identifier(name) => name })
        .then_ignore(just(Token::Equals))
        .then(expr.clone())
        .then_ignore(just(Token::Semicolon))
        .map(|(name, value)| Stmt::VarDecl { name, value });

    let print_stmt = just(Token::Print)
        .ignore_then(just(Token::LParen))
        .ignore_then(expr)
        .then_ignore(just(Token::RParen))
        .then_ignore(just(Token::Semicolon))
        .map(Stmt::Print);

    var_decl.or(print_stmt).repeated().then_ignore(end())
}