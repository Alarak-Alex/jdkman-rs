use std::path::PathBuf;
use anyhow::Result;
use clap::{Parser, Subcommand, Args};
use crate::commands::*;

#[derive(Parser)]
#[command(name = "jrs", version, about = "Rust 版 JDK 管理器")]
pub struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    Init,
    List,
    Default { target: String },
    Add(AddArgs),
    Use { name: String },
    Current,
    Which,
}

#[derive(Args)]
pub struct AddArgs {
    #[arg(value_name="PATH")]
    pub path: PathBuf,
    #[arg(long, value_name="NAME", help="可选名称；未提供则自动生成")]
    pub name: Option<String>,
    #[arg(long, help="同名时允许覆盖")]
    pub replace: bool,
}

pub fn run() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Init => cmd_init(),
        Commands::List => cmd_list(),
        Commands::Default { target } => cmd_default(&target),
        Commands::Add(AddArgs { path, name, replace }) => cmd_add_auto(name.as_deref(), &path, replace),
        Commands::Use { name } => cmd_use(&name),
        Commands::Current => cmd_current(),
        Commands::Which => cmd_which(),
    }
}
