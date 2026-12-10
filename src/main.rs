mod cli;
mod compiler;

use clap::Parser;
use cli::{Cli, Commands};
use serde::{Deserialize};
use logos::Logos;

#[derive(Deserialize)]
struct ReefConfig {
    package: Package,
}

#[derive(Deserialize)]
struct Package {
    entry: String,
}

fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Version => {
            cli::commands::version::run();
        }
        Commands::New { name} => {
            cli::commands::new::run(&name);
        }
        Commands::Compile => {
            let config_str = std::fs::read_to_string("reef.toml").expect("reef.toml was not found!");
            let config: ReefConfig = toml::from_str(&config_str).expect("incorrect format of reef.toml");

            let entry_file = config.package.entry;

            println!("Entry point: {}", entry_file);

            let source = std::fs::read_to_string(&entry_file).expect("Can't read file!");
            let tokens: Vec<_> = compiler::lexer::Token::lexer(&source).filter_map(|t| t.ok()).collect();

            use chumsky::Parser;
            let ast = compiler::parser::parser().parse(tokens);

            match ast {
                Ok(tree) => {
                    let result = compiler::codegen::generate(tree);

                    std::fs::create_dir_all("target").expect("Can't create target");
                    std::fs::write("target/output.sh", result).expect("Can't write file");

                    println!("Compiled");
                }
                Err(errors) => {
                    for e in errors {
                        println!("Syntax error: {:?}", e);
                    }
                }
            }

            if std::path::Path::new(&entry_file).exists() {
                //
            } else {
                println!("File {} isn't existing!", entry_file);
            }
        }
    }
}