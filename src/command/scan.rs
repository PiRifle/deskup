//! `ergomate scan` — list nearby BLE devices and optionally select one.
//!
//! Interactive mode keeps scanning in a background task while a live picker is rendered,
//! so entries update in-place as devices are discovered and verified.
//! In `--no-prompt` mode it performs a finite scan window and exits automatically.
//! If a TTY is attached, the user is prompted to pick a device from the validated list;
//! the selected scanner/protocol binding is written to persistent config for future commands.

use anyhow::{bail, Context, Result};
use btleplug::api::Peripheral as _;
use crossterm::{
    cursor::{Hide, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use indicatif::ProgressBar;
use ratatui::{
    backend::CrosstermBackend,
    layout::{Constraint, Direction, Layout},
    style::{Modifier, Style},
    widgets::{Block, Borders, List, ListItem, ListState, Paragraph},
    Terminal,
};
use std::io::{stdout, IsTerminal};
use std::time::Duration;
use tokio::sync::watch;
use tokio::time;

use crate::bluetooth;
use crate::config::Config;

pub async fn run(no_prompt: bool) -> Result<()> {
    if no_prompt {
        return run_non_interactive_scan().await;
    }

    if !std::io::stdin().is_terminal() {
        bail!(
            "Device selection requires an interactive terminal. Use `ergomate scan --no-prompt` for non-interactive usage."
        );
    }

    run_interactive_picker_scan().await
}

async fn run_non_interactive_scan() -> Result<()> {
    println!("Scanning for Bluetooth devices...\n");

    if bluetooth::debug_mode_enabled() {
        let device = bluetooth::virtual_debug_scan_device()?
            .context("Debug mode enabled but no virtual debug scanner is registered")?;
        println!("✓ Found 1 debug virtual device:\n");
        println!("  {} — {}", device.name, device.address);
        println!("Skipping default-device selection (--no-prompt).");
        return Ok(());
    }

    let spinner = ProgressBar::new_spinner();
    spinner.set_style(
        indicatif::ProgressStyle::default_spinner()
            .tick_strings(&["⠋", "⠙", "⠹", "⠸", "⠼", "⠴", "⠦", "⠧", "⠇", "⠏"])
            .template("{spinner:.cyan} {msg}")
            .context("Failed to configure scan spinner style")?,
    );
    spinner.set_message("Scanning...");
    spinner.enable_steady_tick(Duration::from_millis(80));

    let devices = bluetooth::scan_for_devices("").await?;

    spinner.finish_and_clear();

    if devices.is_empty() {
        println!("No Bluetooth desk devices found.");
        return Ok(());
    }

    println!("✓ Found {} desk device(s):\n", devices.len());

    let mut names: Vec<String> = Vec::new();
    for d in &devices {
        if let Some(props) = d.properties().await? {
            let name = props.local_name.unwrap_or_else(|| "(unnamed)".into());
            let addr = props.address;
            println!("  {} — {}", name, addr);
            names.push(name);
        }
    }

    if names.is_empty() {
        return Ok(());
    }

    println!("Skipping default-device selection (--no-prompt).");
    Ok(())
}

async fn run_interactive_picker_scan() -> Result<()> {
    println!("Scanning for Bluetooth desk devices...\n");

    let scanner = bluetooth::RealtimeDeskScanner::new("").await?;
    let (snapshot_tx, mut snapshot_rx) = watch::channel(Vec::<bluetooth::ScanDevice>::new());
    let (stop_tx, stop_rx) = watch::channel(false);

    let scan_task = tokio::spawn(scan_worker(scanner, snapshot_tx, stop_rx));
    let selected = interactive_picker_loop(&mut snapshot_rx).await;
    let _ = stop_tx.send(true);
    let final_snapshot = scan_task
        .await
        .context("Background scan task failed to join")??;

    let selected = selected?;
    let devices: Vec<bluetooth::ScanDevice> = final_snapshot
        .into_iter()
        .filter(|d| d.status == bluetooth::ScanDeviceStatus::Desk)
        .collect();

    if devices.is_empty() {
        println!("No Bluetooth desk devices found.");
        return Ok(());
    }

    println!("✓ Found {} desk device(s):\n", devices.len());
    for d in &devices {
        println!("  {} — {}", d.name, d.address);
    }

    if let Some(chosen) = selected {
        let binding = chosen.binding.clone().with_context(|| {
            format!(
                "Selected device '{}' is missing scanner/protocol binding data",
                chosen.name
            )
        })?;
        let mut config = match Config::load() {
            Ok(config) => config,
            Err(err) if should_reset_config_for_scan(&err) => {
                println!(
                    "\n⚠ Existing config schema is incompatible. Rewriting config with the selected device."
                );
                Config::default()
            }
            Err(err) => return Err(err),
        };
        config.device = Some(chosen.name.clone());
        config.binding = Some(binding.clone());
        config.save()?;
        println!(
            "\n✓ Saved '{}' with scanner '{}' and protocol '{}'.",
            chosen.name, binding.scanner_display_name, binding.protocol_display_name
        );
    }

    Ok(())
}

async fn scan_worker(
    mut scanner: bluetooth::RealtimeDeskScanner,
    snapshot_tx: watch::Sender<Vec<bluetooth::ScanDevice>>,
    mut stop_rx: watch::Receiver<bool>,
) -> Result<Vec<bluetooth::ScanDevice>> {
    let _ = snapshot_tx.send(scanner.snapshot());

    loop {
        if *stop_rx.borrow() {
            break;
        }

        scanner.tick().await?;
        let _ = snapshot_tx.send(scanner.snapshot());

        tokio::select! {
            stop_signal = stop_rx.changed() => {
                if stop_signal.is_err() || *stop_rx.borrow() {
                    break;
                }
            }
            _ = time::sleep(Duration::from_millis(250)) => {}
        }
    }

    scanner.stop().await?;
    let final_snapshot = scanner.snapshot();
    let _ = snapshot_tx.send(final_snapshot.clone());
    Ok(final_snapshot)
}

async fn interactive_picker_loop(
    snapshot_rx: &mut watch::Receiver<Vec<bluetooth::ScanDevice>>,
) -> Result<Option<bluetooth::ScanDevice>> {
    let mut terminal = init_picker_terminal()?;
    let mut selected_index = 0usize;
    let mut status_line: Option<String> = None;
    let mut snapshot = snapshot_rx.borrow().clone();
    let mut list_state = ListState::default();

    let loop_result = async {
        loop {
            if snapshot_rx.has_changed().unwrap_or(false) {
                snapshot = snapshot_rx.borrow_and_update().clone();
                if !snapshot.is_empty() && selected_index >= snapshot.len() {
                    selected_index = snapshot.len() - 1;
                }
            }

            if snapshot.is_empty() {
                list_state.select(None);
            } else {
                list_state.select(Some(selected_index));
            }

            draw_picker(
                &mut terminal,
                &snapshot,
                &mut list_state,
                status_line.as_deref(),
            )?;

            if !event::poll(Duration::from_millis(120)).context("Failed to poll keyboard input")? {
                continue;
            }

            if let Event::Key(key) = event::read().context("Failed to read keyboard input")? {
                if key.kind != KeyEventKind::Press && key.kind != KeyEventKind::Repeat {
                    continue;
                }
                match key.code {
                    KeyCode::Esc => return Ok(None),
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(None);
                    }
                    KeyCode::Up => {
                        status_line = None;
                        selected_index = selected_index.saturating_sub(1);
                    }
                    KeyCode::Down => {
                        status_line = None;
                        if !snapshot.is_empty() && selected_index + 1 < snapshot.len() {
                            selected_index += 1;
                        }
                    }
                    KeyCode::Enter => {
                        if snapshot.is_empty() {
                            status_line = Some("Waiting for desks to appear...".to_string());
                            continue;
                        }
                        let selected = &snapshot[selected_index];
                        if selected.status == bluetooth::ScanDeviceStatus::Desk {
                            return Ok(Some(selected.clone()));
                        }

                        status_line = Some(match selected.status {
                            bluetooth::ScanDeviceStatus::Discovered
                            | bluetooth::ScanDeviceStatus::Validating => {
                                format!(
                                    "'{}' is still verifying. Wait for the label to update.",
                                    selected.name
                                )
                            }
                            bluetooth::ScanDeviceStatus::Rejected => {
                                format!("'{}' is not a compatible desk.", selected.name)
                            }
                            bluetooth::ScanDeviceStatus::ValidationFailed => {
                                format!("'{}' failed verification.", selected.name)
                            }
                            bluetooth::ScanDeviceStatus::Desk => unreachable!(),
                        });
                    }
                    _ => {}
                }
            }
        }
    }
    .await;

    let restore_result = restore_picker_terminal(&mut terminal);
    if let Err(err) = restore_result {
        if loop_result.is_ok() {
            return Err(err);
        }
    }

    loop_result
}

fn draw_picker(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
    snapshot: &[bluetooth::ScanDevice],
    list_state: &mut ListState,
    status_line: Option<&str>,
) -> Result<()> {
    let validated_count = snapshot
        .iter()
        .filter(|d| d.status == bluetooth::ScanDeviceStatus::Desk)
        .count();

    terminal
        .draw(|frame| {
            let layout = Layout::default()
                .direction(Direction::Vertical)
                .constraints([
                    Constraint::Length(1),
                    Constraint::Min(4),
                    Constraint::Length(2),
                ])
                .split(frame.size());

            frame.render_widget(
                Paragraph::new("Live device picker (↑/↓ move, Enter select, Esc cancel)"),
                layout[0],
            );

            let items: Vec<ListItem> = if snapshot.is_empty() {
                vec![ListItem::new("Waiting for BLT_* desk devices...")]
            } else {
                snapshot
                    .iter()
                    .map(|device| ListItem::new(picker_item_label(device)))
                    .collect()
            };

            let list = List::new(items)
                .block(
                    Block::default()
                        .borders(Borders::ALL)
                        .title(format!("Discovered devices ({validated_count} verified)")),
                )
                .highlight_symbol("❯ ")
                .highlight_style(Style::default().add_modifier(Modifier::BOLD));

            if snapshot.is_empty() {
                frame.render_widget(list, layout[1]);
            } else {
                frame.render_stateful_widget(list, layout[1], list_state);
            }

            frame.render_widget(Paragraph::new(status_line.unwrap_or("")), layout[2]);
        })
        .context("Failed to draw live picker")?;
    Ok(())
}

fn init_picker_terminal() -> Result<Terminal<CrosstermBackend<std::io::Stdout>>> {
    let mut out = stdout();
    enable_raw_mode().context("Failed to enable terminal raw mode")?;
    execute!(out, EnterAlternateScreen, Hide).context("Failed to initialize picker terminal")?;
    let backend = CrosstermBackend::new(out);
    let mut terminal = Terminal::new(backend).context("Failed to create picker terminal")?;
    terminal
        .clear()
        .context("Failed to clear picker terminal")?;
    Ok(terminal)
}

fn restore_picker_terminal(
    terminal: &mut Terminal<CrosstermBackend<std::io::Stdout>>,
) -> Result<()> {
    disable_raw_mode().context("Failed to disable terminal raw mode")?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen, Show)
        .context("Failed to restore terminal screen")?;
    terminal
        .show_cursor()
        .context("Failed to show terminal cursor")?;
    Ok(())
}

fn picker_item_label(device: &bluetooth::ScanDevice) -> String {
    match device.status {
        bluetooth::ScanDeviceStatus::Desk => {
            let scanner = device
                .scanner_display_name
                .clone()
                .unwrap_or_else(|| "unknown-scanner".to_string());
            let protocol = device
                .protocol_display_name
                .clone()
                .unwrap_or_else(|| "unknown-protocol".to_string());
            format!(
                "{} ({}) [{} / {}]",
                device.name, device.address, scanner, protocol
            )
        }
        bluetooth::ScanDeviceStatus::Discovered | bluetooth::ScanDeviceStatus::Validating => {
            format!("{} ({}) [verifying...]", device.name, device.address)
        }
        bluetooth::ScanDeviceStatus::Rejected => {
            format!("{} ({}) [not compatible]", device.name, device.address)
        }
        bluetooth::ScanDeviceStatus::ValidationFailed => {
            format!("{} ({}) [verification failed]", device.name, device.address)
        }
    }
}

fn should_reset_config_for_scan(err: &anyhow::Error) -> bool {
    let message = format!("{err:#}");
    message.contains("Unsupported config schema version")
        || message.contains("Legacy config schema")
}

#[cfg(test)]
mod tests {
    use super::should_reset_config_for_scan;

    #[test]
    fn allows_schema_mismatch_reset_for_scan() {
        let err = anyhow::anyhow!("Unsupported config schema version 1 (supported: 2)");
        assert!(should_reset_config_for_scan(&err));
    }

    #[test]
    fn rejects_unrelated_config_errors_for_scan_reset() {
        let err = anyhow::anyhow!("Failed to read /tmp/config.json");
        assert!(!should_reset_config_for_scan(&err));
    }
}
