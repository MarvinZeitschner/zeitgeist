use chrono::{DateTime, Utc};
use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[clap(author, version, about = "A sophisticated CLI time tracker", long_about = None)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    #[clap(subcommand)]
    Task(TaskCommands),
    #[clap(subcommand)]
    Space(SpaceCommands),
    Report(ReportArgs),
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

#[derive(Args, Debug)]
pub struct ReportArgs {
    #[arg(short, long)]
    pub space: Option<String>,
    #[arg(short, long)]
    pub task: Option<String>,
    #[arg(long)]
    pub from: Option<DateTime<Utc>>,
    #[arg(long)]
    pub to: Option<DateTime<Utc>>,
    #[arg(long)]
    pub group_by: Option<String>,
}
