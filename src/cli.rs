use clap::{Args, Parser, Subcommand};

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
    End(EndArgs),
    List(ListArgs),
    Rm { name: String },
}

#[derive(Args, Debug)]
pub struct ListArgs {
    #[arg(short, long)]
    pub task: Option<String>,
}

#[derive(Args, Debug)]
pub struct EndArgs {
    pub name: String,

    #[arg(short, long)]
    pub comment: Option<String>,
}
