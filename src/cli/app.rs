use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[clap(author, version, about = "A sophisticated CLI time tracker", long_about = None)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    // AddSpace {
    //     name: String,
    // },
    // List(ListArgs),
    #[clap(subcommand)]
    Task(TaskCommands),
    #[clap(subcommand)]
    Space(SpaceCommands),
    // Report(ReportCommands),
    // Status,
}

#[derive(Subcommand, Debug)]
pub enum TaskCommands {
    Add { name: String, space: Option<String> },
    Start { name: String },
    End { comment: Option<String> },
    Suspend,
    Resume,
}

#[derive(Subcommand, Debug)]
pub enum SpaceCommands {
    Add { name: String },
}
