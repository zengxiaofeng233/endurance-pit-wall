use crate::{TelemetryCapabilities, TelemetryError, TelemetrySource};
use async_trait::async_trait;
use domain::{
    ConnectionState, DataQuality, Game, PitState, SessionState, TelemetryFrame, TelemetrySourceId,
    TyreState, VehicleState,
};
use std::sync::{Arc, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::{broadcast, watch};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MockCommand {
    Pause,
    Resume,
    Speed(u8),
    Disconnect(bool),
    CompleteLap,
    EnterPits(bool),
    SwitchSource,
}

#[derive(Debug, Clone)]
struct MockState {
    running: bool,
    paused: bool,
    speed: u8,
    disconnected: bool,
    in_pits: bool,
    sequence: u64,
    completed_laps: u32,
    source_id: TelemetrySourceId,
    fuel_liters: f64,
}

pub struct MockTelemetrySource {
    state: Arc<RwLock<MockState>>,
    sender: broadcast::Sender<TelemetryFrame>,
    stop_sender: watch::Sender<bool>,
}

impl Default for MockTelemetrySource {
    fn default() -> Self {
        let (sender, _) = broadcast::channel(128);
        let (stop_sender, _) = watch::channel(false);
        Self {
            state: Arc::new(RwLock::new(MockState {
                running: false,
                paused: false,
                speed: 1,
                disconnected: false,
                in_pits: false,
                sequence: 0,
                completed_laps: 0,
                source_id: TelemetrySourceId::new(),
                fuel_liters: 110.0,
            })),
            sender,
            stop_sender,
        }
    }
}

impl MockTelemetrySource {
    pub fn command(&self, command: MockCommand) -> Result<(), TelemetryError> {
        let mut state = self.state.write().map_err(|_| TelemetryError::NotRunning)?;
        match command {
            MockCommand::Pause => state.paused = true,
            MockCommand::Resume => state.paused = false,
            MockCommand::Speed(speed @ (1 | 5 | 20)) => state.speed = speed,
            MockCommand::Speed(_) => return Err(TelemetryError::NotRunning),
            MockCommand::Disconnect(value) => state.disconnected = value,
            MockCommand::CompleteLap => {
                state.completed_laps += 1;
                state.fuel_liters = (state.fuel_liters - 2.6).max(0.0);
            }
            MockCommand::EnterPits(value) => state.in_pits = value,
            MockCommand::SwitchSource => {
                state.source_id = TelemetrySourceId::new();
            }
        }
        Ok(())
    }

    #[must_use]
    pub fn snapshot(&self) -> TelemetryFrame {
        let mut state = self.state.write().expect("mock state lock");
        state.sequence += 1;
        let degradation = f64::from(state.completed_laps % 27) * 0.35;
        TelemetryFrame {
            source_id: state.source_id,
            sequence: state.sequence,
            captured_at_utc_ms: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map_or(0, |duration| duration.as_millis() as i64),
            vehicle: VehicleState {
                speed_kph: Some(if state.in_pits { 70.0 } else { 218.0 }),
                fuel_liters: Some(state.fuel_liters),
                engine_rpm: Some(7_100),
                gear: Some(5),
            },
            tyres: TyreState {
                temperature_celsius: [Some(86.0 + degradation); 4],
                pressure_psi: [Some(27.4); 4],
            },
            session: SessionState {
                track_name: Some("Spa-Francorchamps".into()),
                car_model: Some("GT3 #27".into()),
                source_local_completed_laps: Some(state.completed_laps),
                current_lap_time_ms: Some(67_000),
                previous_lap_time_ms: Some(138_000 + (degradation * 1_000.0) as u32),
            },
            pit_state: if state.in_pits {
                PitState::PitLane
            } else {
                PitState::Track
            },
            data_quality: DataQuality::default(),
        }
    }
}

#[async_trait]
impl TelemetrySource for MockTelemetrySource {
    fn source_id(&self) -> TelemetrySourceId {
        self.state
            .read()
            .map_or_else(|_| TelemetrySourceId::new(), |state| state.source_id)
    }
    fn game(&self) -> Game {
        Game::Mock
    }
    fn connection_state(&self) -> ConnectionState {
        self.state
            .read()
            .map_or(ConnectionState::Disconnected, |state| {
                if state.disconnected {
                    ConnectionState::Disconnected
                } else if state.running {
                    ConnectionState::Mock
                } else {
                    ConnectionState::Stopped
                }
            })
    }
    fn capabilities(&self) -> TelemetryCapabilities {
        TelemetryCapabilities {
            fuel: true,
            tyres: true,
            pit_state: true,
            completed_laps: true,
        }
    }
    async fn start(&self) -> Result<(), TelemetryError> {
        {
            let mut state = self
                .state
                .write()
                .map_err(|_| TelemetryError::AlreadyRunning)?;
            if state.running {
                return Err(TelemetryError::AlreadyRunning);
            }
            state.running = true;
        }
        let state = Arc::clone(&self.state);
        let sender = self.sender.clone();
        let mut stop = self.stop_sender.subscribe();
        tokio::spawn(async move {
            loop {
                if *stop.borrow() {
                    break;
                }
                let delay_ms = state
                    .read()
                    .map_or(200, |value| 200 / u64::from(value.speed));
                tokio::select! {
                    _ = tokio::time::sleep(std::time::Duration::from_millis(delay_ms.max(10))) => {
                        let should_send = state.read().is_ok_and(|value| !value.paused && !value.disconnected);
                        if should_send {
                            let frame = build_frame(&state);
                            let _ = sender.send(frame);
                        }
                    }
                    changed = stop.changed() => { if changed.is_err() || *stop.borrow() { break; } }
                }
            }
        });
        Ok(())
    }
    async fn stop(&self) -> Result<(), TelemetryError> {
        let _ = self.stop_sender.send(true);
        if let Ok(mut state) = self.state.write() {
            state.running = false;
        }
        Ok(())
    }
    fn subscribe(&self) -> broadcast::Receiver<TelemetryFrame> {
        self.sender.subscribe()
    }
}

fn build_frame(state: &Arc<RwLock<MockState>>) -> TelemetryFrame {
    let mut value = state.write().expect("mock state lock");
    value.sequence += 1;
    TelemetryFrame {
        source_id: value.source_id,
        sequence: value.sequence,
        captured_at_utc_ms: 0,
        vehicle: VehicleState {
            speed_kph: Some(218.0),
            fuel_liters: Some(value.fuel_liters),
            engine_rpm: Some(7_100),
            gear: Some(5),
        },
        tyres: TyreState {
            temperature_celsius: [Some(88.0); 4],
            pressure_psi: [Some(27.4); 4],
        },
        session: SessionState {
            track_name: Some("Spa-Francorchamps".into()),
            car_model: Some("GT3 #27".into()),
            source_local_completed_laps: Some(value.completed_laps),
            current_lap_time_ms: Some(67_000),
            previous_lap_time_ms: Some(138_000),
        },
        pit_state: if value.in_pits {
            PitState::PitLane
        } else {
            PitState::Track
        },
        data_quality: DataQuality::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mock_generates_fuel_and_tyre_degradation() {
        let source = MockTelemetrySource::default();
        let first = source.snapshot();
        source.command(MockCommand::CompleteLap).unwrap();
        let second = source.snapshot();
        assert!(second.vehicle.fuel_liters.unwrap() < first.vehicle.fuel_liters.unwrap());
        assert!(
            second.tyres.temperature_celsius[0].unwrap()
                > first.tyres.temperature_celsius[0].unwrap()
        );
    }

    #[test]
    fn mock_switches_source_without_changing_local_laps() {
        let source = MockTelemetrySource::default();
        source.command(MockCommand::CompleteLap).unwrap();
        let before = source.snapshot();
        source.command(MockCommand::SwitchSource).unwrap();
        let after = source.snapshot();
        assert_ne!(before.source_id, after.source_id);
        assert_eq!(
            before.session.source_local_completed_laps,
            after.session.source_local_completed_laps
        );
    }
}
