//! ergomate-cli — control AOKE Bluetooth desks from the command line.
//!
//! # Architecture
//!
//! ```
//! main.rs          CLI entry-point (clap arg parsing, command dispatch)
//! bluetooth/       BLE adapter management and device discovery
//! desk.rs          DeskService — high-level BLE session (connect / set_height / …)
//! protocol/        Frame encoding / decoding for the desk's BLE protocol
//! command/         CLI command handlers (thin wrappers around DeskService)
//! ```

mod bluetooth;
mod command;
mod desk;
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

    /// Manage saved height presets (stored locally, no desk connection needed for save)
    Preset {
        #[command(subcommand)]
        cmd: PresetCmd,
    },

    /// Print current desk height
    Status,
}

#[derive(Subcommand, Debug)]
enum PresetCmd {
    /// Save a height to a preset slot
    Save {
        /// Preset slot number (1–4)
        #[arg(value_name = "N")]
        n: u8,
        /// Height in centimetres
        #[arg(value_name = "CM")]
        cm: f32,
    },
    /// Move desk to the height stored in a preset slot
    Go {
        /// Preset slot number (1–4)
        #[arg(value_name = "N")]
        n: u8,
    },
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
        Commands::Preset { cmd } => match cmd {
            PresetCmd::Save { n, cm } => command::preset::save(n, cm).await,
            PresetCmd::Go { n } => command::preset::go(&cli.device, n).await,
        },
        Commands::Status => command::status::run(&cli.device).await,
    }
}
