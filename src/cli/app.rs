use chrono::{DateTime, NaiveDate, Utc};
use clap::{Args, Parser, Subcommand, ValueEnum};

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
    Log { name: String },
    Suspend,
    Resume,
    Move { task: String, space: String },
}

#[derive(Subcommand, Debug)]
pub enum SpaceCommands {
    Add { name: String },
}

fn parse_date(s: &str) -> Result<DateTime<Utc>, String> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Utc));
    }

    if let Ok(date) = NaiveDate::parse_from_str(s, "%Y-%m-%d") {
        return Ok(DateTime::<Utc>::from_naive_utc_and_offset(
            date.and_hms_opt(0, 0, 0).unwrap(),
            Utc,
        ));
    }

    Err(format!("Invalid date format: {}", s))
}

#[derive(Debug, Clone, ValueEnum)]
pub enum GroupByArgs {
    Daily,
    Weekly,
    Monthly,
    None,
}

#[derive(Args, Debug)]
pub struct ReportArgs {
    #[arg(short, long)]
    pub space: Option<String>,
    #[arg(short, long)]
    pub task: Option<String>,
    #[arg(long, value_parser = parse_date)]
    pub from: Option<DateTime<Utc>>,
    #[arg(long, value_parser = parse_date)]
    pub to: Option<DateTime<Utc>>,
    #[arg(long)]
    pub group_by: Option<GroupByArgs>,
}
