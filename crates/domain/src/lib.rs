use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

macro_rules! domain_id {
    ($name:ident) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            #[must_use]
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}

domain_id!(RaceSessionId);
domain_id!(TeamCarId);
domain_id!(DriverId);
domain_id!(DeviceId);
domain_id!(TelemetrySourceId);
domain_id!(StintId);
domain_id!(LapId);
domain_id!(ScheduleEntryId);
domain_id!(DomainEventId);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Game {
    AssettoCorsa,
    Mock,
    Replay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ConnectionState {
    WaitingForGame,
    Connecting,
    Live,
    Mock,
    Disconnected,
    Stale,
    IncompleteFrame,
    IncompatibleVersion,
    PlatformUnsupported,
    Stopped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Availability {
    Available,
    Unavailable,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capability<T> {
    pub availability: Availability,
    pub value: Option<T>,
    pub reason: Option<String>,
}

impl<T> Capability<T> {
    #[must_use]
    pub const fn available(value: T) -> Self {
        Self {
            availability: Availability::Available,
            value: Some(value),
            reason: None,
        }
    }
    #[must_use]
    pub fn unavailable(reason: impl Into<String>) -> Self {
        Self {
            availability: Availability::Unavailable,
            value: None,
            reason: Some(reason.into()),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LapClassification {
    Normal,
    FirstLap,
    OutLap,
    InLap,
    YellowFlag,
    PitLane,
    Invalid,
    Incident,
    DataGap,
    ManualExcluded,
}

impl LapClassification {
    #[must_use]
    pub const fn eligible_for_pace(self) -> bool {
        matches!(self, Self::Normal | Self::FirstLap)
    }
    #[must_use]
    pub const fn eligible_for_fuel(self) -> bool {
        matches!(self, Self::Normal | Self::FirstLap | Self::OutLap)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StrategyMode {
    Base,
    Extend,
    Short,
    FuelSave,
    BoxNow,
    DriverChange,
    Repair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QualityLevel {
    Good,
    Degraded,
    Bad,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DataQuality {
    pub level: QualityLevel,
    pub reasons: Vec<String>,
}

impl Default for DataQuality {
    fn default() -> Self {
        Self {
            level: QualityLevel::Good,
            reasons: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VehicleState {
    pub speed_kph: Option<f64>,
    pub fuel_liters: Option<f64>,
    pub engine_rpm: Option<u32>,
    pub gear: Option<i8>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TyreState {
    pub temperature_celsius: [Option<f64>; 4],
    pub pressure_psi: [Option<f64>; 4],
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionState {
    pub track_name: Option<String>,
    pub car_model: Option<String>,
    pub source_local_completed_laps: Option<u32>,
    pub current_lap_time_ms: Option<u32>,
    pub previous_lap_time_ms: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PitState {
    Track,
    PitLane,
    PitBox,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TelemetryFrame {
    pub source_id: TelemetrySourceId,
    pub sequence: u64,
    pub captured_at_utc_ms: i64,
    pub vehicle: VehicleState,
    pub tyres: TyreState,
    pub session: SessionState,
    pub pit_state: PitState,
    pub data_quality: DataQuality,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaceSession {
    pub id: RaceSessionId,
    pub name: String,
    pub track_name: String,
    pub planned_start_utc_ms: i64,
    pub planned_end_utc_ms: i64,
    pub actual_start_utc_ms: Option<i64>,
    pub actual_end_utc_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamCar {
    pub id: TeamCarId,
    pub race_session_id: RaceSessionId,
    pub number: String,
    pub model: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Driver {
    pub id: DriverId,
    pub display_name: String,
    pub short_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Device {
    pub id: DeviceId,
    pub display_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TelemetrySourceIdentity {
    pub id: TelemetrySourceId,
    pub device_id: DeviceId,
    pub game: Game,
    pub instance_name: String,
    pub source_epoch: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stint {
    pub id: StintId,
    pub race_session_id: RaceSessionId,
    pub team_car_id: TeamCarId,
    pub driver_id: DriverId,
    pub ordinal: u32,
    pub actual_start_utc_ms: Option<i64>,
    pub actual_end_utc_ms: Option<i64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lap {
    pub id: LapId,
    pub race_session_id: RaceSessionId,
    pub team_car_id: TeamCarId,
    pub stint_id: StintId,
    pub driver_id: DriverId,
    pub telemetry_source_id: TelemetrySourceId,
    pub logical_lap_number: u32,
    pub stint_lap_number: u32,
    pub completed_at_utc_ms: i64,
    pub lap_time_ms: Option<u32>,
    pub fuel_used_liters: Option<f64>,
    pub fuel_remaining_liters: Option<f64>,
    pub classification: LapClassification,
    pub data_quality: DataQuality,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleEntry {
    pub id: ScheduleEntryId,
    pub race_session_id: RaceSessionId,
    pub team_car_id: TeamCarId,
    pub stint_ordinal: u32,
    pub driver_id: DriverId,
    pub planned_start_utc_ms: i64,
    pub predicted_start_utc_ms: Option<i64>,
    pub actual_start_utc_ms: Option<i64>,
    pub planned_end_utc_ms: i64,
    pub predicted_end_utc_ms: Option<i64>,
    pub actual_end_utc_ms: Option<i64>,
    pub planned_laps: u32,
    pub predicted_laps: Option<u32>,
    pub completed_laps: u32,
    pub strategy: StrategyMode,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DomainEvent {
    pub event_id: DomainEventId,
    pub schema_version: u16,
    pub kind: String,
    pub occurred_at_utc_ms: i64,
    pub race_session_id: RaceSessionId,
    pub team_car_id: Option<TeamCarId>,
    pub source_device_id: DeviceId,
    pub payload: Value,
}

#[cfg(test)]
mod tests {
    use super::LapClassification;

    #[test]
    fn invalid_laps_are_excluded_from_pace() {
        assert!(!LapClassification::Invalid.eligible_for_pace());
        assert!(!LapClassification::PitLane.eligible_for_pace());
        assert!(LapClassification::Normal.eligible_for_pace());
    }
}
