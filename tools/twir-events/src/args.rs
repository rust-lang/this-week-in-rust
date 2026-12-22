use std::path::PathBuf;

use clap::{Args as ClapArgs, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(about = "Lint or update This Week in Rust events")]
pub struct Args {
    /// Log API responses and event normalization decisions
    #[arg(long, global = true, default_value_t = false)]
    pub debug: bool,
    /// Maximum diagnostics (lint stops at this limit; update scans all events)
    #[arg(short = 'l', long, global = true, default_value_t = 20)]
    pub error_limit: u16,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand, Debug)]
pub enum Command {
    /// Validate a draft without modifying it
    Lint(DraftArgs),
    /// Fix events and optionally fetch and merge sources, then write atomically
    Update {
        #[command(flatten)]
        draft: DraftArgs,
        /// Configured Meetup and Luma event sources to fetch
        #[arg(long)]
        event_sources: Option<PathBuf>,
    },
}

#[derive(ClapArgs, Debug)]
pub struct DraftArgs {
    /// TWIR draft markdown file to lint or update
    #[arg(short, long)]
    pub draft: PathBuf,
}
