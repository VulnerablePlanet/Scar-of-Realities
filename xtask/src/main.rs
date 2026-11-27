//! Automatización del workspace: `cargo xtask <tarea>`.

use anyhow::Result;
use clap::{Parser, Subcommand};

mod architecture;

#[derive(Parser)]
#[command(name = "xtask", about = "Tareas del workspace de Scar of Realities")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Verifica las fronteras de dependencia entre crates.
    ArchitectureCheck,
    /// Lista el árbol de crates con su capa.
    ArchitectureInfo,
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::ArchitectureCheck => architecture::check()?,
        Command::ArchitectureInfo => architecture::info()?,
    }
    Ok(())
}
