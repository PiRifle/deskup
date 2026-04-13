//! ergomate-cli — control AOKE Bluetooth desks from the command line.
//!
//! # Architecture
//!
//! ```
//! main.rs          CLI entry-point (clap arg parsing, command dispatch)
//! config.rs        Persistent config (device, …) stored via `dirs`
//! device/          Generic scanner/protocol contracts and helpers
//! plugins/         Concrete scanner/protocol plugin collections
//! bluetooth/       BLE adapter management and device discovery
//! desk.rs          DeskService — high-level BLE session (connect / set_height / …)
//! command/         CLI command handlers (thin wrappers around DeskService)
//! ```

mod bluetooth;
mod command;
mod config;
mod desk;
mod device;
mod plugins;
mod preset_config;

use anyhow::Result;
use clap::{Parser, Subcommand};
use log::info;

use crate::config::Config;
use crate::desk::DeskConnectionTarget;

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

fn parse_height_arg(raw: &str) -> std::result::Result<f32, String> {
    let cm = raw
        .parse::<f32>()
        .map_err(|_| format!("`{raw}` is not a valid height in centimetres"))?;
    command::height_util::validate_height_cm(cm).map_err(|err| err.to_string())?;
    Ok(cm)
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Scan for nearby Bluetooth devices and optionally save one as default.
    Scan {
        /// Skip interactive device selection (safe for scripts/CI).
        #[arg(long)]
        no_prompt: bool,
    },

    /// Move desk to a specific height in centimetres (e.g. 72)
    Height {
        /// Target height in centimetres
        #[arg(value_name = "CM", value_parser = parse_height_arg)]
        cm: f32,
    },

    /// Manage saved height presets (stored locally, no desk connection needed for save)
    Preset {
        #[command(subcommand)]
        cmd: PresetCmd,
    },

    /// Print current desk height.
    Status {
        /// Output machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
}

#[derive(Subcommand, Debug)]
enum PresetCmd {
    /// Save a height to a named preset
    Save {
        /// Preset name (alphanumeric, dashes, underscores)
        #[arg(value_name = "NAME", value_parser = command::preset::parse_name_arg)]
        name: String,
        /// Height in centimetres
        #[arg(value_name = "CM", value_parser = parse_height_arg)]
        cm: f32,
    },
    /// Move desk to the height stored in a named preset
    Go {
        /// Preset name
        #[arg(value_name = "NAME", value_parser = command::preset::parse_name_arg)]
        name: String,
    },
    /// List all saved presets
    List {
        /// Output machine-readable JSON.
        #[arg(long)]
        json: bool,
    },
    /// Delete a preset
    Delete {
        /// Preset name
        #[arg(value_name = "NAME", value_parser = command::preset::parse_name_arg)]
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

    // Resolve command connection target:
    // CLI --device (name filter) > persisted scanner/protocol binding.
    // Commands that do not require a connection (Scan, Preset Save/List/Delete) skip this.
    let resolve_target = || -> Result<DeskConnectionTarget> {
        if let Some(d) = cli.device.clone() {
            return Ok(DeskConnectionTarget::NameFilter(d));
        }
        let cfg = Config::load()?;
        cfg.binding
            .map(DeskConnectionTarget::SavedBinding)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "No saved device binding. Run `ergomate scan` to select a device, \
                 or pass --device <NAME>."
                )
            })
    };

    info!("ergomate-cli starting");

    match cli.command {
        Commands::Scan { no_prompt } => command::scan::run(no_prompt).await,
        Commands::Height { cm } => {
            let target = resolve_target()?;
            command::height::run(&target, cm).await
        }
        Commands::Preset { cmd } => match cmd {
            PresetCmd::Save { name, cm } => command::preset::save(name, cm).await,
            PresetCmd::Go { name } => {
                let target = resolve_target()?;
                command::preset::go(&target, name).await
            }
            PresetCmd::List { json } => command::preset::list(json).await,
            PresetCmd::Delete { name } => command::preset::delete(name).await,
        },
        Commands::Status { json } => {
            let target = resolve_target()?;
            command::status::run(&target, json).await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Cli, Commands, PresetCmd};
    use clap::Parser;

    #[test]
    fn accepts_non_interactive_scan_flag() {
        let cli = Cli::try_parse_from(["ergomate", "scan", "--no-prompt"]).expect("valid args");
        assert!(matches!(cli.command, Commands::Scan { no_prompt: true }));
    }

    #[test]
    fn rejects_invalid_height_during_parse() {
        let err = Cli::try_parse_from(["ergomate", "height", "0"]).expect_err("invalid height");
        assert!(err.to_string().contains("Height must be greater than 0 cm"));
    }

    #[test]
    fn rejects_non_numeric_height_during_parse() {
        let err =
            Cli::try_parse_from(["ergomate", "height", "abc"]).expect_err("invalid height format");
        assert!(err
            .to_string()
            .contains("`abc` is not a valid height in centimetres"));
    }

    #[test]
    fn rejects_unrepresentable_height_during_parse() {
        let err = Cli::try_parse_from(["ergomate", "height", "7000"])
            .expect_err("height exceeds wire-format bounds");
        assert!(err.to_string().contains("Height is too large"));
    }

    #[test]
    fn rejects_invalid_preset_name_during_parse() {
        let err = Cli::try_parse_from(["ergomate", "preset", "save", "bad name", "72"])
            .expect_err("invalid preset name");
        assert!(err.to_string().contains("Preset name must contain only"));
    }

    #[test]
    fn accepts_device_override_for_height_command() {
        let cli = Cli::try_parse_from(["ergomate", "--device", "Desk_1", "height", "72"])
            .expect("valid args");
        assert_eq!(cli.device.as_deref(), Some("Desk_1"));
        assert!(matches!(cli.command, Commands::Height { cm: 72.0 }));
    }

    #[test]
    fn supports_json_output_flags() {
        let status_cli = Cli::try_parse_from(["ergomate", "status", "--json"]).expect("valid args");
        assert!(matches!(
            status_cli.command,
            Commands::Status { json: true }
        ));

        let preset_list_cli =
            Cli::try_parse_from(["ergomate", "preset", "list", "--json"]).expect("valid args");
        assert!(matches!(
            preset_list_cli.command,
            Commands::Preset {
                cmd: PresetCmd::List { json: true }
            }
        ));
    }
}
