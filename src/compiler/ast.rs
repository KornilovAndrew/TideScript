#[derive(Debug, Clone)]
pub enum Stmt {
    VarDecl {
        type_name: String,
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