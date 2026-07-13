use domain::{DomainEvent, Lap, RaceSession, RaceSessionId};
use rusqlite::{Connection, OptionalExtension, params};
use std::path::Path;
use thiserror::Error;
use tokio::sync::{mpsc, oneshot};
use uuid::Uuid;

const MIGRATION_001: &str = include_str!("../migrations/001_initial.sql");

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("storage writer stopped")]
    WriterStopped,
    #[error("invalid persisted identifier: {0}")]
    InvalidUuid(String),
}

pub struct Repository {
    connection: Connection,
}

impl Repository {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let connection = Connection::open(path)?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        connection.busy_timeout(std::time::Duration::from_secs(2))?;
        let mut repository = Self { connection };
        repository.migrate()?;
        Ok(repository)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let connection = Connection::open_in_memory()?;
        connection.pragma_update(None, "foreign_keys", "ON")?;
        let mut repository = Self { connection };
        repository.migrate()?;
        Ok(repository)
    }

    pub fn migrate(&mut self) -> Result<(), StorageError> {
        let transaction = self.connection.transaction()?;
        transaction.execute_batch("CREATE TABLE IF NOT EXISTS schema_migrations(version INTEGER PRIMARY KEY, applied_at_utc_ms INTEGER NOT NULL);")?;
        let applied: bool = transaction.query_row(
            "SELECT EXISTS(SELECT 1 FROM schema_migrations WHERE version = 1)",
            [],
            |row| row.get(0),
        )?;
        if !applied {
            transaction.execute_batch(MIGRATION_001)?;
            transaction.execute("INSERT INTO schema_migrations(version, applied_at_utc_ms) VALUES (1, unixepoch('subsec') * 1000)", [])?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub fn save_session(&self, session: &RaceSession) -> Result<(), StorageError> {
        self.connection.execute(
            "INSERT INTO race_sessions(id, name, track_name, planned_start_utc_ms, planned_end_utc_ms, actual_start_utc_ms, actual_end_utc_ms, status, updated_at_utc_ms) VALUES (?1,?2,?3,?4,?5,?6,?7,'active',?8) ON CONFLICT(id) DO UPDATE SET name=excluded.name, track_name=excluded.track_name, actual_start_utc_ms=excluded.actual_start_utc_ms, actual_end_utc_ms=excluded.actual_end_utc_ms, status=CASE WHEN excluded.actual_end_utc_ms IS NULL THEN 'active' ELSE 'finished' END, updated_at_utc_ms=excluded.updated_at_utc_ms",
            params![session.id.0.to_string(), session.name, session.track_name, session.planned_start_utc_ms, session.planned_end_utc_ms, session.actual_start_utc_ms, session.actual_end_utc_ms, now_utc_ms()],
        )?;
        Ok(())
    }

    pub fn recover_active_session(&self) -> Result<Option<RaceSession>, StorageError> {
        let row = self.connection.query_row(
            "SELECT id,name,track_name,planned_start_utc_ms,planned_end_utc_ms,actual_start_utc_ms,actual_end_utc_ms FROM race_sessions WHERE status='active' ORDER BY updated_at_utc_ms DESC LIMIT 1",
            [],
            |row| Ok((row.get::<_, String>(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?, row.get(6)?)),
        ).optional()?;
        row.map(
            |(
                id,
                name,
                track_name,
                planned_start_utc_ms,
                planned_end_utc_ms,
                actual_start_utc_ms,
                actual_end_utc_ms,
            )| {
                let id = Uuid::parse_str(&id).map_err(|_| StorageError::InvalidUuid(id))?;
                Ok(RaceSession {
                    id: RaceSessionId(id),
                    name,
                    track_name,
                    planned_start_utc_ms,
                    planned_end_utc_ms,
                    actual_start_utc_ms,
                    actual_end_utc_ms,
                })
            },
        )
        .transpose()
    }

    pub fn insert_lap(&self, lap: &Lap) -> Result<bool, StorageError> {
        let fuel_used_milliliters = lap.fuel_used_liters.map(liters_to_milliliters);
        let fuel_remaining_milliliters = lap.fuel_remaining_liters.map(liters_to_milliliters);
        let changed = self.connection.execute(
            "INSERT OR IGNORE INTO laps(id,race_session_id,team_car_id,stint_id,driver_id,telemetry_source_id,logical_lap_number,stint_lap_number,completed_at_utc_ms,lap_time_ms,fuel_used_milliliters,fuel_remaining_milliliters,classification,data_quality_json) VALUES (?1,?2,?3,?4,?5,?6,?7,?8,?9,?10,?11,?12,?13,?14)",
            params![lap.id.0.to_string(), lap.race_session_id.0.to_string(), lap.team_car_id.0.to_string(), lap.stint_id.0.to_string(), lap.driver_id.0.to_string(), lap.telemetry_source_id.0.to_string(), lap.logical_lap_number, lap.stint_lap_number, lap.completed_at_utc_ms, lap.lap_time_ms, fuel_used_milliliters, fuel_remaining_milliliters, format!("{:?}",lap.classification), serde_json::to_string(&lap.data_quality)?],
        )?;
        Ok(changed == 1)
    }

    pub fn append_event(&self, event: &DomainEvent) -> Result<bool, StorageError> {
        let changed = self.connection.execute(
            "INSERT OR IGNORE INTO domain_events(event_id,schema_version,kind,occurred_at_utc_ms,race_session_id,team_car_id,source_device_id,payload_json) VALUES (?1,?2,?3,?4,?5,?6,?7,?8)",
            params![event.event_id.0.to_string(), event.schema_version, event.kind, event.occurred_at_utc_ms, event.race_session_id.0.to_string(), event.team_car_id.map(|id| id.0.to_string()), event.source_device_id.0.to_string(), serde_json::to_string(&event.payload)?],
        )?;
        Ok(changed == 1)
    }

    #[must_use]
    pub fn connection(&self) -> &Connection {
        &self.connection
    }
}

#[derive(Debug)]
pub enum WriteRequest {
    Lap(Box<Lap>, oneshot::Sender<Result<bool, StorageError>>),
    Event(
        Box<DomainEvent>,
        oneshot::Sender<Result<bool, StorageError>>,
    ),
    Shutdown(oneshot::Sender<()>),
}

#[derive(Clone)]
pub struct StorageWriter {
    sender: mpsc::Sender<WriteRequest>,
}

impl StorageWriter {
    pub fn spawn(path: impl AsRef<Path> + Send + 'static) -> Self {
        let (sender, mut receiver) = mpsc::channel::<WriteRequest>(256);
        let path = path.as_ref().to_path_buf();
        tokio::task::spawn_blocking(move || {
            let repository = Repository::open(path);
            while let Some(request) = receiver.blocking_recv() {
                match request {
                    WriteRequest::Lap(lap, reply) => {
                        let _ = reply.send(
                            repository
                                .as_ref()
                                .map_err(clone_error)
                                .and_then(|repo| repo.insert_lap(&lap)),
                        );
                    }
                    WriteRequest::Event(event, reply) => {
                        let _ = reply.send(
                            repository
                                .as_ref()
                                .map_err(clone_error)
                                .and_then(|repo| repo.append_event(&event)),
                        );
                    }
                    WriteRequest::Shutdown(reply) => {
                        let _ = reply.send(());
                        break;
                    }
                }
            }
        });
        Self { sender }
    }

    pub async fn insert_lap(&self, lap: Lap) -> Result<bool, StorageError> {
        let (reply, response) = oneshot::channel();
        self.sender
            .send(WriteRequest::Lap(Box::new(lap), reply))
            .await
            .map_err(|_| StorageError::WriterStopped)?;
        response.await.map_err(|_| StorageError::WriterStopped)?
    }

    pub async fn shutdown(&self) -> Result<(), StorageError> {
        let (reply, response) = oneshot::channel();
        self.sender
            .send(WriteRequest::Shutdown(reply))
            .await
            .map_err(|_| StorageError::WriterStopped)?;
        response.await.map_err(|_| StorageError::WriterStopped)
    }
}

fn clone_error(error: &StorageError) -> StorageError {
    StorageError::InvalidUuid(error.to_string())
}
fn liters_to_milliliters(value: f64) -> i64 {
    (value * 1_000.0).round() as i64
}
fn now_utc_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{
        DataQuality, DriverId, LapClassification, LapId, StintId, TeamCarId, TelemetrySourceId,
    };

    fn lap(session_id: RaceSessionId, car_id: TeamCarId, logical: u32) -> Lap {
        Lap {
            id: LapId::new(),
            race_session_id: session_id,
            team_car_id: car_id,
            stint_id: StintId::new(),
            driver_id: DriverId::new(),
            telemetry_source_id: TelemetrySourceId::new(),
            logical_lap_number: logical,
            stint_lap_number: logical,
            completed_at_utc_ms: 1000,
            lap_time_ms: Some(138_000),
            fuel_used_liters: Some(2.6),
            fuel_remaining_liters: Some(70.0),
            classification: LapClassification::Normal,
            data_quality: DataQuality::default(),
        }
    }

    #[test]
    fn migration_creates_all_stage_one_tables() {
        let repository = Repository::open_in_memory().unwrap();
        let count: i64 = repository.connection().query_row("SELECT count(*) FROM sqlite_master WHERE type='table' AND name IN ('race_sessions','team_cars','drivers','devices','stints','laps','schedule_entries','telemetry_sources','domain_events','app_settings')", [], |row| row.get(0)).unwrap();
        assert_eq!(count, 10);
    }

    #[test]
    fn duplicate_completed_lap_is_ignored_by_business_key() {
        let repository = Repository::open_in_memory().unwrap();
        let session = RaceSessionId::new();
        let car = TeamCarId::new();
        let first = lap(session, car, 1);
        seed_relations(&repository, &first);
        assert!(repository.insert_lap(&first).unwrap());
        assert!(!repository.insert_lap(&lap(session, car, 1)).unwrap());
    }

    #[test]
    fn active_session_survives_repository_reopen() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("recovery.db");
        let session = RaceSession {
            id: RaceSessionId::new(),
            name: "24H".into(),
            track_name: "Spa".into(),
            planned_start_utc_ms: 1,
            planned_end_utc_ms: 2,
            actual_start_utc_ms: Some(1),
            actual_end_utc_ms: None,
        };
        Repository::open(&path)
            .unwrap()
            .save_session(&session)
            .unwrap();
        let recovered = Repository::open(&path)
            .unwrap()
            .recover_active_session()
            .unwrap()
            .unwrap();
        assert_eq!(recovered, session);
    }

    fn seed_relations(repo: &Repository, sample: &Lap) {
        repo.connection.execute("INSERT INTO race_sessions(id,name,track_name,planned_start_utc_ms,planned_end_utc_ms,status,updated_at_utc_ms) VALUES (?1,'race','Spa',0,1,'active',0)", [sample.race_session_id.0.to_string()]).unwrap();
        repo.connection.execute("INSERT INTO team_cars(id,race_session_id,car_number,car_model) VALUES (?1,?2,'27','GT3')", params![sample.team_car_id.0.to_string(), sample.race_session_id.0.to_string()]).unwrap();
        repo.connection
            .execute(
                "INSERT INTO drivers(id,display_name,short_name) VALUES (?1,'Driver','DRV')",
                [sample.driver_id.0.to_string()],
            )
            .unwrap();
        repo.connection.execute("INSERT INTO devices(id,display_name,first_seen_utc_ms,last_seen_utc_ms) VALUES (?1,'PC',0,0)", [Uuid::new_v4().to_string()]).unwrap();
        repo.connection.execute("INSERT INTO telemetry_sources(id,device_id,game,instance_name,source_epoch,capabilities_json) SELECT ?1,id,'mock','Mock',1,'{}' FROM devices LIMIT 1", [sample.telemetry_source_id.0.to_string()]).unwrap();
        repo.connection.execute("INSERT INTO stints(id,race_session_id,team_car_id,driver_id,ordinal,strategy) VALUES (?1,?2,?3,?4,1,'base')", params![sample.stint_id.0.to_string(), sample.race_session_id.0.to_string(), sample.team_car_id.0.to_string(), sample.driver_id.0.to_string()]).unwrap();
    }
}
