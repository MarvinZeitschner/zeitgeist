use clap::{Args, Parser, Subcommand};

#[derive(Parser, Debug)]
#[clap(author, version, about = "A sophisticated CLI time tracker", long_about = None)]
pub struct Cli {
    #[clap(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    // AddTask {
    //     task_name: String,
    //     space_name: Option<String>,
    // },
    // AddSpace {
    //     name: String,
    // },
    // List(ListArgs),
    // Start {
    //     task: String,
    // },
    // End(EndArgs),
    // Suspend,
    // Resume,
    #[clap(subcommand)]
    Task(TaskCommands),
    // Space(SpaceCommands),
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

// #[derive(Args, Debug)]
// pub struct ListArgs {
//     #[arg(short, long)]
//     pub task: Option<String>,
// }
//
// #[derive(Args, Debug)]
// pub struct EndArgs {
//     #[arg(short, long)]
//     pub comment: Option<String>,
// }
