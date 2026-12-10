use crate::compiler::ast::{Expr, Stmt};

pub fn generate(program: Vec<Stmt>) -> String {
    let mut output = String::from("#!/bin/bash\n");

    for stmt in program {
        match stmt {
            Stmt::Print(expr) => {
                let value = match expr {
                    Expr::String(s) => s,
                };
                output.push_str(&format!("echo \"{}\"\n", value));
            }
        }
    }
    
    output
}