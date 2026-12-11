#[derive(Debug, Clone)]
pub enum Stmt {
    VarDecl {
        name: String,
        value: Expr,
    },
    Print(Expr),
}

#[derive(Debug, Clone)]
pub enum Expr {
    Bool(bool),
    Number(i64),
    String(String),
    Identifier(String),
}