mod ffi;
mod mock;
#[cfg(windows)]
mod windows_source;

use async_trait::async_trait;
use domain::{ConnectionState, Game, TelemetryFrame, TelemetrySourceId};
use thiserror::Error;
use tokio::sync::broadcast;

pub use ffi::{AcGraphics, AcPhysics, AcStatic, decode_utf16};
pub use mock::{MockCommand, MockTelemetrySource};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TelemetryCapabilities {
    pub fuel: bool,
    pub tyres: bool,
    pub pit_state: bool,
    pub completed_laps: bool,
}

#[derive(Debug, Error)]
pub enum TelemetryError {
    #[error("telemetry source is already running")]
    AlreadyRunning,
    #[error("telemetry source is not running")]
    NotRunning,
    #[error("platform is not supported")]
    PlatformUnsupported,
    #[error("replay source is an interface skeleton in Stage 1")]
    ReplayUnavailable,
    #[error("shared memory version is unsupported: {0}")]
    SharedMemoryVersionUnsupported(String),
    #[error("shared memory frame was not stable")]
    IncompleteFrame,
    #[error("UTF-16 data is invalid")]
    InvalidUtf16,
    #[error("Windows shared memory error: {0}")]
    Windows(String),
}

#[async_trait]
pub trait TelemetrySource: Send + Sync {
    fn source_id(&self) -> TelemetrySourceId;
    fn game(&self) -> Game;
    fn connection_state(&self) -> ConnectionState;
    fn capabilities(&self) -> TelemetryCapabilities;
    async fn start(&self) -> Result<(), TelemetryError>;
    async fn stop(&self) -> Result<(), TelemetryError>;
    fn subscribe(&self) -> broadcast::Receiver<TelemetryFrame>;
}

pub struct ReplayTelemetrySource {
    id: TelemetrySourceId,
    sender: broadcast::Sender<TelemetryFrame>,
}

impl Default for ReplayTelemetrySource {
    fn default() -> Self {
        let (sender, _) = broadcast::channel(1);
        Self {
            id: TelemetrySourceId::new(),
            sender,
        }
    }
}

#[async_trait]
impl TelemetrySource for ReplayTelemetrySource {
    fn source_id(&self) -> TelemetrySourceId {
        self.id
    }
    fn game(&self) -> Game {
        Game::Replay
    }
    fn connection_state(&self) -> ConnectionState {
        ConnectionState::Stopped
    }
    fn capabilities(&self) -> TelemetryCapabilities {
        TelemetryCapabilities {
            fuel: false,
            tyres: false,
            pit_state: false,
            completed_laps: false,
        }
    }
    async fn start(&self) -> Result<(), TelemetryError> {
        Err(TelemetryError::ReplayUnavailable)
    }
    async fn stop(&self) -> Result<(), TelemetryError> {
        Ok(())
    }
    fn subscribe(&self) -> broadcast::Receiver<TelemetryFrame> {
        self.sender.subscribe()
    }
}

pub struct AssettoCorsaTelemetrySource {
    id: TelemetrySourceId,
    sender: broadcast::Sender<TelemetryFrame>,
    state: std::sync::Arc<std::sync::RwLock<ConnectionState>>,
    stop_sender: tokio::sync::watch::Sender<bool>,
    task: tokio::sync::Mutex<Option<tokio::task::JoinHandle<()>>>,
}

impl Default for AssettoCorsaTelemetrySource {
    fn default() -> Self {
        let (sender, _) = broadcast::channel(64);
        let (stop_sender, _) = tokio::sync::watch::channel(false);
        Self {
            id: TelemetrySourceId::new(),
            sender,
            state: std::sync::Arc::new(std::sync::RwLock::new(ConnectionState::WaitingForGame)),
            stop_sender,
            task: tokio::sync::Mutex::new(None),
        }
    }
}

#[async_trait]
impl TelemetrySource for AssettoCorsaTelemetrySource {
    fn source_id(&self) -> TelemetrySourceId {
        self.id
    }
    fn game(&self) -> Game {
        Game::AssettoCorsa
    }
    fn connection_state(&self) -> ConnectionState {
        self.state
            .read()
            .map_or(ConnectionState::Disconnected, |state| *state)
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
        #[cfg(windows)]
        {
            let mut task = self.task.lock().await;
            if task.as_ref().is_some_and(|handle| !handle.is_finished()) {
                return Err(TelemetryError::AlreadyRunning);
            }
            let _ = self.stop_sender.send(false);
            if let Ok(mut state) = self.state.write() {
                *state = ConnectionState::Connecting;
            }
            let runner = crate::windows_source::run_sampling_loop(
                self.id,
                self.sender.clone(),
                std::sync::Arc::clone(&self.state),
                self.stop_sender.subscribe(),
            );
            *task = Some(tokio::spawn(runner));
            Ok(())
        }
        #[cfg(not(windows))]
        {
            if let Ok(mut state) = self.state.write() {
                *state = ConnectionState::PlatformUnsupported;
            }
            Err(TelemetryError::PlatformUnsupported)
        }
    }
    async fn stop(&self) -> Result<(), TelemetryError> {
        let _ = self.stop_sender.send(true);
        if let Some(task) = self.task.lock().await.take() {
            let _ = task.await;
        }
        if let Ok(mut state) = self.state.write() {
            *state = ConnectionState::Stopped;
        }
        Ok(())
    }
    fn subscribe(&self) -> broadcast::Receiver<TelemetryFrame> {
        self.sender.subscribe()
    }
}
