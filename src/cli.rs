use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "zeitgeist", version, about = "A simple time-tracker CLI")]
pub struct Cli {
    #[command(subcommand)]
    pub cmd: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Start { task_name: String },
    List,
    Rm { task_name: String },
}
