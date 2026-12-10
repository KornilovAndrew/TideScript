pub mod commands;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "reef", version, about = "Package manager TideScript")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Version,
    New { name: String, },
    Compile,
}