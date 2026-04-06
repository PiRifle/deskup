//! ergomate-cli — control AOKE Bluetooth desks from the command line.
//!
//! # Architecture
//!
//! ```
//! main.rs          CLI entry-point (clap arg parsing, command dispatch)
//! config.rs        Persistent config (device, …) stored via `dirs`
//! bluetooth/       BLE adapter management and device discovery
//! desk.rs          DeskService — high-level BLE session (connect / set_height / …)
//! protocol/        Frame encoding / decoding for the desk's BLE protocol
//! command/         CLI command handlers (thin wrappers around DeskService)
//! ```

mod bluetooth;
mod command;
mod config;
mod desk;
mod protocol;

use anyhow::Result;
use clap::{Parser, Subcommand};
use log::info;

use crate::config::Config;

// ---------------------------------------------------------------------------
// CLI definition
// ---------------------------------------------------------------------------

/// ergomate — control your AOKE Bluetooth desk
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Cli {
    /// Bluetooth device name to connect to (partial match).
    /// If omitted, the device saved via `ergomate scan` is used.
    #[arg(short, long)]
    device: Option<String>,

    /// Verbose logging (-v, -vv, …)
    #[arg(short, long, action = clap::ArgAction::Count)]
    verbose: u8,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Scan for nearby Bluetooth devices and optionally save one as default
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
    /// Save a height to a named preset
    Save {
        /// Preset name (alphanumeric, dashes, underscores)
        #[arg(value_name = "NAME")]
        name: String,
        /// Height in centimetres
        #[arg(value_name = "CM")]
        cm: f32,
    },
    /// Move desk to the height stored in a named preset
    Go {
        /// Preset name
        #[arg(value_name = "NAME")]
        name: String,
    },
    /// List all saved presets
    List,
    /// Delete a preset
    Delete {
        /// Preset name
        #[arg(value_name = "NAME")]
        name: String,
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

    // Resolve the device: CLI flag > saved config.
    // Commands that do not require a device (Scan, Preset Save) skip this.
    let resolve_device = || -> Result<String> {
        if let Some(d) = cli.device.clone() {
            return Ok(d);
        }
        let cfg = Config::load()?;
        cfg.device.ok_or_else(|| {
            anyhow::anyhow!(
                "No device configured. Run `ergomate scan` to select one, \
                 or pass --device <NAME>."
            )
        })
    };

    info!("ergomate-cli starting");

    match cli.command {
        Commands::Scan => command::scan::run().await,
        Commands::Height { cm } => {
            let device = resolve_device()?;
            command::height::run(&device, cm).await
        }
        Commands::Preset { cmd } => match cmd {
            PresetCmd::Save { name, cm } => command::preset::save(name, cm).await,
            PresetCmd::Go { name } => {
                let device = resolve_device()?;
                command::preset::go(&device, name).await
            }
            PresetCmd::List => command::preset::list().await,
            PresetCmd::Delete { name } => command::preset::delete(name).await,
        },
        Commands::Status => {
            let device = resolve_device()?;
            command::status::run(&device).await
        }
    }
}
