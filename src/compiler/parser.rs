use chumsky::prelude::*;
use crate::compiler::ast::{Expr, Stmt};
use crate::compiler::lexer::Token;

pub fn parser() -> impl Parser<Token, Vec<Stmt>, Error = Simple<Token>> + Clone {
    let string_atom = select! {
        Token::StringLiteral(s) => Expr::String(s),
    };

    let print_stmt = just(Token::Print)
        .ignore_then(just(Token::LParen))
        .ignore_then(string_atom)
        .then_ignore(just(Token::RParen))
        .then_ignore(just(Token::Semicolon))
        .map(Stmt::Print);

    print_stmt.repeated().then_ignore(end())
}