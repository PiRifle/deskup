//! ergomate-cli — control AOKE Bluetooth desks from the command line.
//!
//! # Architecture
//!
//! ```
//! main.rs          CLI entry-point (clap arg parsing, command dispatch)
//! bluetooth/       BLE adapter management and device discovery
//! protocol/        Frame encoding / decoding for the desk's BLE protocol
//! command/         High-level desk commands (height set, preset recall, …)
//! ```
//!
//! # Getting started
//!
//! 1. Follow the reverse-engineering workflow in `docs/reverse_engineering.md`
//!    to capture and decode the desk's BLE protocol.
//! 2. Fill in the frame constants in `src/protocol/frames.rs`.
//! 3. Implement the command handlers in `src/command/`.
//! 4. Run `cargo run -- --help` to verify the CLI.

mod bluetooth;
mod command;
mod protocol;

use anyhow::Result;
use clap::{Parser, Subcommand};
use log::info;

// ---------------------------------------------------------------------------
// CLI definition
// ---------------------------------------------------------------------------

/// ergomate — control your AOKE Bluetooth desk
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Bluetooth device name to connect to (partial match)
    #[arg(short, long, default_value = "AOKE")]
    device: String,

    /// Verbose logging (-v, -vv, …)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// List nearby Bluetooth devices
    Scan,

    /// Move desk to a specific height in centimetres (e.g. 72)
    Height {
        /// Target height in centimetres
        #[arg(value_name = "CM")]
        cm: f32,
    },

    /// Recall a saved preset (1–4)
    Preset {
        /// Preset slot number
        #[arg(value_name = "N")]
        n: u8,
    },

    /// Stop desk movement immediately
    Stop,

    /// Print current desk height
    Status,
}

// ---------------------------------------------------------------------------
// Entry point
// ---------------------------------------------------------------------------

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialise env_logger; respect RUST_LOG, fall back to verbosity flag.
    let log_level = match cli.verbose {
        0 => "warn",
        1 => "info",
        _ => "debug",
    };
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or(log_level)).init();

    info!("ergomate-cli starting (device filter: {:?})", cli.device);

    match cli.command {
        Commands::Scan => command::scan::run().await,
        Commands::Height { cm } => command::height::run(&cli.device, cm).await,
        Commands::Preset { n } => command::preset::run(&cli.device, n).await,
        Commands::Stop => command::stop::run(&cli.device).await,
        Commands::Status => command::status::run(&cli.device).await,
    }
}
