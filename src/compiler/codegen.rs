use crate::compiler::ast::{Expr, Stmt};

pub fn generate(program: Vec<Stmt>) -> String {
    let mut output = String::from("#!/bin/bash\n");

    for stmt in program {
        match stmt {
            Stmt::VarDecl { type_name ,name, value} => {
                let val_str = match &value {
                    Expr::Number(n) => {
                        if type_name == "int8" {
                            if *n < -128 || *n > 127 {
                                output.push_str(&format!("echo \"Error: The value {} cannot be stored in an int8\"\n", n));
                                return output;
                            }
                        } else if type_name == "int16" {
                            if *n < -32768 || *n > 32767 {
                                output.push_str(&format!("echo \"Error: The value {} cannot be stored in an int16\"\n", n));
                                return output;
                            }
                        } else if type_name == "int32" {
                            if *n < -2147483648 || *n > 2147483647 {
                                output.push_str(&format!("echo \"Error; The value {} cannot be stored in an int32\"\n", n));
                                return output;
                            }
                        } else if type_name == "uint" {
                            if *n < 0 {
                                output.push_str(&format!("echo \"Error: The value {} cannot be stored in an uint\"\n", n));
                                return output;
                            }
                        } else if type_name == "uint8" {
                            if *n < 0 || *n > 255 {
                                output.push_str(&format!("echo \"Error: The value {} cannot be stored in an uint\"\n", n));
                                return output;
                            }
                        } else if type_name == "uint16" {
                            if *n < 0 || *n > 65535 {
                                output.push_str(&format!("echo \"Error: The value {} cannot be stored in an uint\"\n", n));
                                return output;
                            }
                        } else if type_name == "uint32" {
                            if *n < 0 || *n > 4294967295 {
                                output.push_str(&format!("echo \"Error: The value {} cannot be stored in an uint\"\n", n));
                                return output; 
                            }
                        }

                        n.to_string()
                    }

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