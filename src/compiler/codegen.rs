use crate::compiler::ast::{Expr, Stmt};

pub fn generate(program: Vec<Stmt>) -> String {
    let mut output = String::from("#!/bin/bash\n");

    for stmt in program {
        match stmt {
            Stmt::VarDecl { name, value} => {
                let val_str = match value {
                    Expr::Number(n) => n.to_string(),
                    _ => eval_bool(value),
                };
                output.push_str(&format!("{}={}\n", name, val_str));
            }

            Stmt::Print(expr) => {
                match expr {
                    Expr::Identifier(id) => output.push_str(&format!("echo ${}\n", id)),
                    Expr::String(s) => output.push_str(&format!("echo \"{}\"\n", s)),
                    Expr::Number(n) => output.push_str(&format!("echo {}\n", n)),
                    Expr::Bool(b) => {
                        let val = if b { "true" } else { "false" };
                        output.push_str(&format!("echo {}\n", val));
                    }
                }
            }
        }
    }
    
    output
}

fn eval_bool(expr: Expr) -> String {
    match expr {
        Expr::Bool(b) => if b { "true".to_string() } else { "false".to_string() },
        Expr::Number(n) => if n == 0 { "false".to_string() } else { "true".to_string() },
        Expr::Identifier(id) => format!("${}", id),
        Expr::String(s) => format!("\"{}\"", s),
    }
}