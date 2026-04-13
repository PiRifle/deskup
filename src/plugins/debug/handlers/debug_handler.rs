//! Virtual debug handler: same command->protocol->transport pipeline without BLE.

use anyhow::{anyhow, Result};
use futures::future::LocalBoxFuture;
use log::info;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::time::{sleep, Duration};

use crate::core::contracts::{DeskHandler, DeskProtocol, DeskTransport};
use crate::plugins::debug::protocols::debug_protocol::{encode_height_notification, DebugProtocol};

const TICK_INTERVAL: Duration = Duration::from_millis(120);
const LOOP_DT_SEC: f32 = 0.12;
const KP: f32 = 0.22;
const KI: f32 = 0.02;
const KD: f32 = 0.0;
const INTEGRAL_LIMIT: f32 = 90.0;
const MAX_STEP_CM_PER_TICK: f32 = 0.35;
const MIN_STEP_CM_PER_TICK: f32 = 0.10;
const HOLD_BAND_CM: f32 = 0.35;
const REACHED_TOLERANCE_CM: f32 = 0.30;
const MAX_STEPS: u16 = 180;
const START_MIN_CM: f32 = 68.0;
const START_MAX_CM: f32 = 122.0;

#[derive(Debug)]
struct DebugState {
    current_cm: f32,
    integral_error: f32,
    previous_error: f32,
    stop_requested: bool,
}

pub struct DebugHandler {
    protocol: DebugProtocol,
    state: Mutex<DebugState>,
}

impl DebugHandler {
    pub fn new() -> Self {
        let start_cm = random_start_height_cm();
        Self {
            protocol: DebugProtocol,
            state: Mutex::new(DebugState {
                current_cm: start_cm,
                integral_error: 0.0,
                previous_error: 0.0,
                stop_requested: false,
            }),
        }
    }

    fn parse_simulated_notification(&self, cm: f32) -> Result<f32> {
        let frame = encode_height_notification(cm);
        self.protocol
            .parse_height_notification(&frame)
            .ok_or_else(|| anyhow!("Failed to parse simulated debug height notification"))
    }

    fn state_mut(&self) -> Result<std::sync::MutexGuard<'_, DebugState>> {
        self.state
            .lock()
            .map_err(|_| anyhow!("Debug handler state lock poisoned"))
    }
}

fn random_start_height_cm() -> f32 {
    let now_ns = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seed = now_ns ^ (u128::from(std::process::id()) << 32);
    let range_tenths = ((START_MAX_CM - START_MIN_CM) * 10.0).round() as u128;
    let offset_tenths = if range_tenths == 0 {
        0
    } else {
        seed % (range_tenths + 1)
    };
    START_MIN_CM + (offset_tenths as f32 / 10.0)
}

impl DeskHandler for DebugHandler {
    fn get_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
    ) -> LocalBoxFuture<'a, Result<Option<f32>>> {
        Box::pin(async move {
            transport.enable_notifications().await?;
            let current = {
                let state = self.state_mut()?;
                state.current_cm
            };
            let value = self.parse_simulated_notification(current)?;
            info!("Virtual debug height: {:.1} cm", value);
            Ok(Some(value))
        })
    }

    fn set_height<'a>(
        &'a self,
        transport: &'a dyn DeskTransport,
        cm: f32,
        on_progress: &'a (dyn Fn(f32) + Send),
    ) -> LocalBoxFuture<'a, Result<f32>> {
        Box::pin(async move {
            transport.enable_notifications().await?;
            let cmd = self.protocol.encode_set_height(cm);
            transport.send_packet(cmd).await?;

            {
                let mut state = self.state_mut()?;
                state.stop_requested = false;
            }

            let mut last_height = self.get_height(transport).await?.unwrap_or(cm);
            for _ in 0..MAX_STEPS {
                sleep(TICK_INTERVAL).await;

                let simulated_height = {
                    let mut state = self.state_mut()?;
                    if state.stop_requested {
                        state.integral_error = 0.0;
                        state.previous_error = 0.0;
                        state.current_cm
                    } else {
                        let error = cm - state.current_cm;
                        if error.abs() <= HOLD_BAND_CM {
                            state.current_cm = cm;
                            state.integral_error = 0.0;
                            state.previous_error = 0.0;
                        } else {
                            state.integral_error = (state.integral_error + error * LOOP_DT_SEC)
                                .clamp(-INTEGRAL_LIMIT, INTEGRAL_LIMIT);
                            let derivative = (error - state.previous_error) / LOOP_DT_SEC;
                            let command =
                                (KP * error) + (KI * state.integral_error) + (KD * derivative);
                            let mut delta =
                                command.clamp(-MAX_STEP_CM_PER_TICK, MAX_STEP_CM_PER_TICK);
                            if delta.abs() < MIN_STEP_CM_PER_TICK {
                                delta = MIN_STEP_CM_PER_TICK * error.signum();
                            }
                            state.current_cm += delta;
                            if (cm - state.current_cm).abs() <= HOLD_BAND_CM {
                                state.current_cm = cm;
                                state.integral_error = 0.0;
                                state.previous_error = 0.0;
                            } else {
                                state.previous_error = error;
                            }
                        }

                        if (cm - state.current_cm).abs() <= REACHED_TOLERANCE_CM {
                            state.current_cm = cm;
                        }

                        state.current_cm
                    }
                };

                let height = self.parse_simulated_notification(simulated_height)?;
                last_height = height;
                info!("Virtual debug height: {:.1} cm", height);
                on_progress(height);

                let stopped = {
                    let state = self.state_mut()?;
                    state.stop_requested
                };
                if stopped {
                    return Ok(last_height);
                }
                if (height - cm).abs() <= REACHED_TOLERANCE_CM {
                    return Ok(height);
                }
            }

            Ok(last_height)
        })
    }

    fn stop<'a>(&'a self, transport: &'a dyn DeskTransport) -> LocalBoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let cmd = self.protocol.encode_stop();
            transport.send_packet(cmd).await?;
            let mut state = self.state_mut()?;
            state.stop_requested = true;
            Ok(())
        })
    }
}
