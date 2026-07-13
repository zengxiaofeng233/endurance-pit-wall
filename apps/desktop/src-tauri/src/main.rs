use domain::{
    DataQuality, DeviceId, DriverId, Lap, LapClassification, LapId, QualityLevel, RaceSession,
    RaceSessionId, StintId, TeamCarId, TelemetrySourceId,
};
use rusqlite::{OptionalExtension, params};
use serde::Serialize;
use std::sync::Mutex;
use storage::Repository;
use tauri::{Emitter, Manager};
use tracing::info;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct BackendSnapshot {
    connection_state: String,
    telemetry_source: String,
    car: String,
    track: String,
    driver: String,
    logical_lap: u32,
    stint: u32,
    fuel_liters: Option<f64>,
    estimated_laps_remaining: Option<u32>,
    last_updated_utc_ms: i64,
    data_quality: String,
    mode: String,
    paused: bool,
    speed: u8,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct LapDto {
    id: String,
    logical_lap: u32,
    stint_lap: u32,
    driver: String,
    lap_time_ms: Option<u32>,
    fuel_used_liters: Option<f64>,
    fuel_remaining_liters: Option<f64>,
    classification: String,
    data_quality: String,
}

struct RuntimeIds {
    session: RaceSessionId,
    car: TeamCarId,
    driver: DriverId,
    device: DeviceId,
    stint: StintId,
    source: TelemetrySourceId,
}

struct AppState {
    repository: Mutex<Repository>,
    snapshot: Mutex<BackendSnapshot>,
    ids: Mutex<RuntimeIds>,
    ac_source: std::sync::Arc<AssettoCorsaTelemetrySource>,
    active_mode: Mutex<String>,
}

#[tauri::command]
fn get_live_snapshot(state: tauri::State<'_, AppState>) -> Result<BackendSnapshot, String> {
    state
        .snapshot
        .lock()
        .map(|value| value.clone())
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn get_laps(state: tauri::State<'_, AppState>) -> Result<Vec<LapDto>, String> {
    let ids = state.ids.lock().map_err(|error| error.to_string())?;
    let repository = state.repository.lock().map_err(|error| error.to_string())?;
    let mut statement = repository.connection().prepare(
        "SELECT laps.id,laps.logical_lap_number,laps.stint_lap_number,drivers.display_name,laps.lap_time_ms,laps.fuel_used_milliliters,laps.fuel_remaining_milliliters,laps.classification,laps.data_quality_json FROM laps JOIN drivers ON drivers.id=laps.driver_id WHERE laps.race_session_id=?1 AND laps.team_car_id=?2 ORDER BY laps.logical_lap_number DESC",
    ).map_err(|error| error.to_string())?;
    let rows = statement
        .query_map(
            params![ids.session.0.to_string(), ids.car.0.to_string()],
            |row| {
                let fuel_used_ml: Option<i64> = row.get(5)?;
                let fuel_remaining_ml: Option<i64> = row.get(6)?;
                let quality_json: String = row.get(8)?;
                let quality = if quality_json.contains("Good") || quality_json.contains("good") {
                    "good"
                } else {
                    "degraded"
                };
                Ok(LapDto {
                    id: row.get(0)?,
                    logical_lap: row.get(1)?,
                    stint_lap: row.get(2)?,
                    driver: row.get(3)?,
                    lap_time_ms: row.get(4)?,
                    fuel_used_liters: fuel_used_ml.map(|value| value as f64 / 1_000.0),
                    fuel_remaining_liters: fuel_remaining_ml.map(|value| value as f64 / 1_000.0),
                    classification: row.get::<_, String>(7)?.to_ascii_lowercase(),
                    data_quality: quality.into(),
                })
            },
        )
        .map_err(|error| error.to_string())?;
    rows.collect::<Result<Vec<_>, _>>()
        .map_err(|error| error.to_string())
}

#[tauri::command]
fn mock_control(
    action: String,
    speed: Option<u8>,
    state: tauri::State<'_, AppState>,
) -> Result<BackendSnapshot, String> {
    *state
        .active_mode
        .lock()
        .map_err(|error| error.to_string())? = "mock".into();
    let mut snapshot = state.snapshot.lock().map_err(|error| error.to_string())?;
    match action.as_str() {
        "pause" => snapshot.paused = true,
        "resume" => snapshot.paused = false,
        "disconnect" => snapshot.connection_state = "disconnected".into(),
        "reconnect" => {
            snapshot.connection_state = "mock".into();
            snapshot.mode = "mock".into();
        }
        "enter_pits" => snapshot.data_quality = "degraded".into(),
        "set_speed" => {
            snapshot.speed = speed
                .filter(|value| [1, 5, 20].contains(value))
                .ok_or("unsupported mock speed")?
        }
        "switch_source" => {
            let mut ids = state.ids.lock().map_err(|error| error.to_string())?;
            ids.source = TelemetrySourceId::new();
            snapshot.telemetry_source = format!("Mock / {}", &ids.source.0.to_string()[..8]);
            snapshot.connection_state = "mock".into();
            snapshot.mode = "mock".into();
            seed_source(&state.repository, &ids)?;
        }
        "complete_lap" => persist_completed_lap(&state, &mut snapshot)?,
        _ => return Err(format!("unsupported mock action: {action}")),
    }
    snapshot.last_updated_utc_ms = now_utc_ms();
    Ok(snapshot.clone())
}

fn persist_completed_lap(state: &AppState, snapshot: &mut BackendSnapshot) -> Result<(), String> {
    snapshot.logical_lap = snapshot.logical_lap.saturating_add(1);
    let fuel = (snapshot.fuel_liters.unwrap_or(110.0) - 2.6).max(0.0);
    snapshot.fuel_liters = Some(fuel);
    snapshot.estimated_laps_remaining = Some((fuel / 2.6).floor() as u32);
    snapshot.connection_state = "mock".into();
    snapshot.mode = "mock".into();
    let ids = state.ids.lock().map_err(|error| error.to_string())?;
    let lap = Lap {
        id: LapId::new(),
        race_session_id: ids.session,
        team_car_id: ids.car,
        stint_id: ids.stint,
        driver_id: ids.driver,
        telemetry_source_id: ids.source,
        logical_lap_number: snapshot.logical_lap,
        stint_lap_number: snapshot.logical_lap.saturating_sub(81),
        completed_at_utc_ms: now_utc_ms(),
        lap_time_ms: Some(138_000 + (snapshot.logical_lap % 7) * 170),
        fuel_used_liters: Some(2.6),
        fuel_remaining_liters: Some(fuel),
        classification: LapClassification::Normal,
        data_quality: DataQuality {
            level: QualityLevel::Good,
            reasons: Vec::new(),
        },
    };
    let inserted = state
        .repository
        .lock()
        .map_err(|error| error.to_string())?
        .insert_lap(&lap)
        .map_err(|error| error.to_string())?;
    if !inserted {
        return Err("completed lap already exists".into());
    }
    info!(logical_lap = snapshot.logical_lap, "mock lap persisted");
    Ok(())
}

fn build_state(app: &tauri::AppHandle) -> Result<AppState, Box<dyn std::error::Error>> {
    let data_dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&data_dir)?;
    let repository = Repository::open(data_dir.join("endurance-pit-wall.db"))?;
    let existing = repository.recover_active_session()?;
    let session = existing.unwrap_or_else(|| RaceSession {
        id: RaceSessionId::new(),
        name: "Spa 24H Mock".into(),
        track_name: "Spa-Francorchamps".into(),
        planned_start_utc_ms: now_utc_ms(),
        planned_end_utc_ms: now_utc_ms() + 86_400_000,
        actual_start_utc_ms: Some(now_utc_ms()),
        actual_end_utc_ms: None,
    });
    repository.save_session(&session)?;
    let connection = repository.connection();
    let car = existing_id(
        connection,
        "SELECT id FROM team_cars WHERE race_session_id=?1 LIMIT 1",
        &session.id.0.to_string(),
    )
    .map(TeamCarId)
    .unwrap_or_default();
    let driver = existing_id(
        connection,
        "SELECT driver_id FROM stints WHERE race_session_id=?1 LIMIT 1",
        &session.id.0.to_string(),
    )
    .map(DriverId)
    .unwrap_or_default();
    let device = existing_id(
        connection,
        "SELECT device_id FROM telemetry_sources LIMIT 1",
        "",
    )
    .map(DeviceId)
    .unwrap_or_default();
    let stint = existing_id(
        connection,
        "SELECT id FROM stints WHERE race_session_id=?1 AND team_car_id=?2 LIMIT 1",
        &format!("{}|{}", session.id.0, car.0),
    )
    .map(StintId)
    .unwrap_or_default();
    let source = existing_id(
        connection,
        "SELECT id FROM telemetry_sources WHERE device_id=?1 LIMIT 1",
        &device.0.to_string(),
    )
    .map(TelemetrySourceId)
    .unwrap_or_default();
    let ids = RuntimeIds {
        session: session.id,
        car,
        driver,
        device,
        stint,
        source,
    };
    seed_relations(&repository, &ids).map_err(std::io::Error::other)?;
    let logical_lap = repository.connection().query_row("SELECT coalesce(max(logical_lap_number),83) FROM laps WHERE race_session_id=?1 AND team_car_id=?2", params![ids.session.0.to_string(), ids.car.0.to_string()], |row| row.get(0))?;
    Ok(AppState {
        repository: Mutex::new(repository),
        ids: Mutex::new(ids),
        ac_source: std::sync::Arc::new(AssettoCorsaTelemetrySource::default()),
        active_mode: Mutex::new("ac".into()),
        snapshot: Mutex::new(BackendSnapshot {
            connection_state: "waiting_for_game".into(),
            telemetry_source: "AC / acpmf".into(),
            car: "GT3 #27".into(),
            track: "Spa-Francorchamps".into(),
            driver: "林伟".into(),
            logical_lap,
            stint: 4,
            fuel_liters: Some(57.2),
            estimated_laps_remaining: Some(20),
            last_updated_utc_ms: now_utc_ms(),
            data_quality: "good".into(),
            mode: "ac".into(),
            paused: false,
            speed: 1,
        }),
    })
}

fn existing_id(connection: &rusqlite::Connection, sql: &str, argument: &str) -> Option<uuid::Uuid> {
    let result = if argument.contains('|') {
        let (first, second) = argument.split_once('|')?;
        connection
            .query_row(sql, params![first, second], |row| row.get::<_, String>(0))
            .optional()
    } else if argument.is_empty() {
        connection
            .query_row(sql, [], |row| row.get::<_, String>(0))
            .optional()
    } else {
        connection
            .query_row(sql, [argument], |row| row.get::<_, String>(0))
            .optional()
    };
    result
        .ok()
        .flatten()
        .and_then(|value| uuid::Uuid::parse_str(&value).ok())
}

fn seed_relations(repository: &Repository, ids: &RuntimeIds) -> Result<(), String> {
    let connection = repository.connection();
    connection.execute("INSERT OR IGNORE INTO team_cars(id,race_session_id,car_number,car_model) VALUES (?1,?2,'27','GT3')", params![ids.car.0.to_string(), ids.session.0.to_string()]).map_err(|error| error.to_string())?;
    connection
        .execute(
            "INSERT OR IGNORE INTO drivers(id,display_name,short_name) VALUES (?1,'林伟','LIN')",
            [ids.driver.0.to_string()],
        )
        .map_err(|error| error.to_string())?;
    connection.execute("INSERT OR IGNORE INTO devices(id,display_name,first_seen_utc_ms,last_seen_utc_ms) VALUES (?1,'Local Windows PC',?2,?2)", params![ids.device.0.to_string(), now_utc_ms()]).map_err(|error| error.to_string())?;
    seed_source_mutex_free(repository, ids)?;
    connection.execute("INSERT OR IGNORE INTO stints(id,race_session_id,team_car_id,driver_id,ordinal,strategy) VALUES (?1,?2,?3,?4,4,'base')", params![ids.stint.0.to_string(), ids.session.0.to_string(), ids.car.0.to_string(), ids.driver.0.to_string()]).map_err(|error| error.to_string())?;
    Ok(())
}

fn seed_source(repository: &Mutex<Repository>, ids: &RuntimeIds) -> Result<(), String> {
    let repository = repository.lock().map_err(|error| error.to_string())?;
    seed_source_mutex_free(&repository, ids)
}

fn seed_source_mutex_free(repository: &Repository, ids: &RuntimeIds) -> Result<(), String> {
    repository.connection().execute("INSERT OR IGNORE INTO telemetry_sources(id,device_id,game,instance_name,source_epoch,capabilities_json) VALUES (?1,?2,'mock','Stage 1 Mock',1,'{\"fuel\":true,\"tyres\":true}')", params![ids.source.0.to_string(), ids.device.0.to_string()]).map_err(|error| error.to_string())?;
    Ok(())
}

fn now_utc_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| duration.as_millis() as i64)
}

fn connection_state_name(state: domain::ConnectionState) -> &'static str {
    match state {
        domain::ConnectionState::WaitingForGame => "waiting_for_game",
        domain::ConnectionState::Connecting => "connecting",
        domain::ConnectionState::Live => "live",
        domain::ConnectionState::Mock => "mock",
        domain::ConnectionState::Disconnected | domain::ConnectionState::Stopped => "disconnected",
        domain::ConnectionState::Stale => "stale",
        domain::ConnectionState::IncompleteFrame => "incomplete_frame",
        domain::ConnectionState::IncompatibleVersion => "incompatible_version",
        domain::ConnectionState::PlatformUnsupported => "disconnected",
    }
}

async fn publish_ac_snapshots(
    app: tauri::AppHandle,
    source: std::sync::Arc<AssettoCorsaTelemetrySource>,
) {
    let mut frames = source.subscribe();
    if let Err(error) = source.start().await {
        tracing::warn!(%error, "AC telemetry source could not start");
    }
    let mut interval = tokio::time::interval(std::time::Duration::from_millis(200));
    loop {
        interval.tick().await;
        let state = app.state::<AppState>();
        if state
            .active_mode
            .lock()
            .map_or(true, |mode| mode.as_str() != "ac")
        {
            continue;
        }
        let mut snapshot = match state.snapshot.lock() {
            Ok(value) => value,
            Err(_) => break,
        };
        while let Ok(frame) = frames.try_recv() {
            snapshot.car = frame
                .session
                .car_model
                .unwrap_or_else(|| "Unavailable".into());
            snapshot.track = frame
                .session
                .track_name
                .unwrap_or_else(|| "Unavailable".into());
            snapshot.fuel_liters = frame.vehicle.fuel_liters;
            snapshot.estimated_laps_remaining = frame
                .vehicle
                .fuel_liters
                .map(|fuel| (fuel / 2.6).floor() as u32);
            snapshot.last_updated_utc_ms = frame.captured_at_utc_ms;
            snapshot.data_quality = match frame.data_quality.level {
                QualityLevel::Good => "good",
                QualityLevel::Degraded => "degraded",
                QualityLevel::Bad => "bad",
                QualityLevel::Unavailable => "unavailable",
            }
            .into();
        }
        snapshot.connection_state = connection_state_name(source.connection_state()).into();
        snapshot.mode = "ac".into();
        let payload = snapshot.clone();
        drop(snapshot);
        let _ = app.emit("telemetry://snapshot", payload);
    }
}

fn main() {
    let app = tauri::Builder::default()
        .setup(|app| {
            let log_dir = app.path().app_log_dir()?;
            std::fs::create_dir_all(&log_dir)?;
            let appender = tracing_appender::rolling::daily(log_dir, "pit-wall.log");
            let (writer, guard) = tracing_appender::non_blocking(appender);
            tracing_subscriber::fmt()
                .with_writer(writer)
                .with_env_filter("info")
                .init();
            app.manage(guard);
            let state = build_state(app.handle())?;
            let source = std::sync::Arc::clone(&state.ac_source);
            app.manage(state);
            tauri::async_runtime::spawn(publish_ac_snapshots(app.handle().clone(), source));
            info!("Endurance Pit Wall Stage 1 started");
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_live_snapshot,
            get_laps,
            mock_control
        ])
        .build(tauri::generate_context!())
        .expect("failed to build Endurance Pit Wall");
    app.run(|app_handle, event| {
        if matches!(event, tauri::RunEvent::Exit) {
            let source = std::sync::Arc::clone(&app_handle.state::<AppState>().ac_source);
            tauri::async_runtime::block_on(async move {
                let _ = source.stop().await;
            });
        }
    });
}
use ac_telemetry::{AssettoCorsaTelemetrySource, TelemetrySource};
