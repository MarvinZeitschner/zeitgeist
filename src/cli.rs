use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "zeitgeist", version, about = "A simple time-tracker CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Add { name: String },
    Start { name: String },
    End { name: String },
    List,
    Rm { name: String },
}
