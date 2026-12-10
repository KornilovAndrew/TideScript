#[derive(Debug, Clone)]
pub enum Stmt {
    Print(Expr),
}

#[derive(Debug, Clone)]
pub enum Expr {
    String(String),
}