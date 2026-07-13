use crate::{AcGraphics, AcPhysics, AcStatic, TelemetryError, decode_utf16};
use domain::{
    ConnectionState, DataQuality, PitState, QualityLevel, SessionState, TelemetryFrame,
    TelemetrySourceId, TyreState, VehicleState,
};
use std::mem::size_of;
use std::sync::{
    Arc, RwLock,
    atomic::{Ordering, fence},
};
use tokio::sync::{broadcast, watch};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Memory::{
    FILE_MAP_READ, MEMORY_MAPPED_VIEW_ADDRESS, MapViewOfFile, OpenFileMappingW, UnmapViewOfFile,
};
use windows::core::PCWSTR;

const SUPPORTED_SHARED_MEMORY_VERSIONS: &[&str] = &["1.6", "1.7"];

struct ReadOnlyMapping {
    handle: HANDLE,
    view: MEMORY_MAPPED_VIEW_ADDRESS,
}

// SAFETY: the view is read-only and ownership of its HANDLE/view pair is unique to this value.
unsafe impl Send for ReadOnlyMapping {}

impl ReadOnlyMapping {
    fn open(name: &str, bytes: usize) -> Result<Self, TelemetryError> {
        let names = [format!("Local\\{name}"), name.to_owned()];
        let mut last_error = String::from("mapping not found");
        for candidate in names {
            let wide: Vec<u16> = candidate.encode_utf16().chain(Some(0)).collect();
            let handle =
                match unsafe { OpenFileMappingW(FILE_MAP_READ.0, false, PCWSTR(wide.as_ptr())) } {
                    Ok(handle) => handle,
                    Err(error) => {
                        last_error = error.to_string();
                        continue;
                    }
                };
            let view = unsafe { MapViewOfFile(handle, FILE_MAP_READ, 0, 0, bytes) };
            if view.Value.is_null() {
                let _ = unsafe { CloseHandle(handle) };
                last_error = windows::core::Error::from_thread().to_string();
                continue;
            }
            return Ok(Self { handle, view });
        }
        Err(TelemetryError::Windows(last_error))
    }

    fn read<T: Copy>(&self) -> T {
        // SAFETY: MapViewOfFile returned a readable view of at least size_of::<T>() bytes.
        unsafe { std::ptr::read_volatile(self.view.Value.cast::<T>()) }
    }

    fn packet_id(&self) -> i32 {
        // SAFETY: physics and graphics mappings start with an aligned i32 packet ID.
        unsafe { std::ptr::read_volatile(self.view.Value.cast::<i32>()) }
    }
}

impl Drop for ReadOnlyMapping {
    fn drop(&mut self) {
        let _ = unsafe { UnmapViewOfFile(self.view) };
        let _ = unsafe { CloseHandle(self.handle) };
    }
}

fn stable_read<T: Copy>(
    mapping: &ReadOnlyMapping,
    packet_id: impl Fn(&T) -> i32,
) -> Result<T, TelemetryError> {
    for _ in 0..3 {
        let before = mapping.packet_id();
        fence(Ordering::Acquire);
        let sample = mapping.read::<T>();
        fence(Ordering::Acquire);
        let after = mapping.packet_id();
        if before >= 0 && before == after && before == packet_id(&sample) {
            return Ok(sample);
        }
        std::hint::spin_loop();
    }
    Err(TelemetryError::IncompleteFrame)
}

fn read_frame(
    source_id: TelemetrySourceId,
    sequence: u64,
) -> Result<TelemetryFrame, TelemetryError> {
    let physics_mapping = ReadOnlyMapping::open("acpmf_physics", size_of::<AcPhysics>())?;
    let graphics_mapping = ReadOnlyMapping::open("acpmf_graphics", size_of::<AcGraphics>())?;
    let static_mapping = ReadOnlyMapping::open("acpmf_static", size_of::<AcStatic>())?;
    let physics = stable_read(&physics_mapping, |sample: &AcPhysics| sample.packet_id)?;
    let graphics = stable_read(&graphics_mapping, |sample: &AcGraphics| sample.packet_id)?;
    let static_data = static_mapping.read::<AcStatic>();
    let shared_memory_version = decode_utf16(&static_data.sm_version)?;
    if !SUPPORTED_SHARED_MEMORY_VERSIONS.contains(&shared_memory_version.as_str()) {
        return Err(TelemetryError::SharedMemoryVersionUnsupported(
            shared_memory_version,
        ));
    }
    let completed_laps = u32::try_from(graphics.completed_laps).ok();
    let previous_lap_time_ms = u32::try_from(graphics.last_time_ms)
        .ok()
        .filter(|value| *value > 0);
    let current_lap_time_ms = u32::try_from(graphics.current_time_ms)
        .ok()
        .filter(|value| *value > 0);
    let engine_rpm = u32::try_from(physics.engine_rpm).ok();
    let gear = i8::try_from(physics.gear).ok();
    let pit_state = if graphics.is_in_pit == 1 {
        PitState::PitBox
    } else {
        PitState::Track
    };
    Ok(TelemetryFrame {
        source_id,
        sequence,
        captured_at_utc_ms: now_utc_ms(),
        vehicle: VehicleState {
            speed_kph: finite_non_negative(physics.speed_kph),
            fuel_liters: finite_non_negative(physics.fuel_liters),
            engine_rpm,
            gear,
        },
        tyres: TyreState {
            temperature_celsius: physics
                .tyre_core_temperature_celsius
                .map(finite_non_negative),
            pressure_psi: physics.wheel_pressure.map(finite_non_negative),
        },
        session: SessionState {
            track_name: non_empty(decode_utf16(&static_data.track)?),
            car_model: non_empty(decode_utf16(&static_data.car_model)?),
            source_local_completed_laps: completed_laps,
            current_lap_time_ms,
            previous_lap_time_ms,
        },
        pit_state,
        data_quality: DataQuality {
            level: QualityLevel::Good,
            reasons: Vec::new(),
        },
    })
}

pub async fn run_sampling_loop(
    source_id: TelemetrySourceId,
    sender: broadcast::Sender<TelemetryFrame>,
    state: Arc<RwLock<ConnectionState>>,
    mut stop: watch::Receiver<bool>,
) {
    let mut sequence = 0_u64;
    loop {
        if *stop.borrow() {
            break;
        }
        sequence = sequence.saturating_add(1);
        match read_frame(source_id, sequence) {
            Ok(frame) => {
                set_state(&state, ConnectionState::Live);
                let _ = sender.send(frame);
            }
            Err(TelemetryError::SharedMemoryVersionUnsupported(_)) => {
                set_state(&state, ConnectionState::IncompatibleVersion)
            }
            Err(TelemetryError::IncompleteFrame) => {
                set_state(&state, ConnectionState::IncompleteFrame)
            }
            Err(_) => set_state(&state, ConnectionState::WaitingForGame),
        }
        tokio::select! {
            () = tokio::time::sleep(std::time::Duration::from_millis(200)) => {}
            changed = stop.changed() => { if changed.is_err() || *stop.borrow() { break; } }
        }
    }
}

fn set_state(state: &RwLock<ConnectionState>, next: ConnectionState) {
    if let Ok(mut value) = state.write() {
        *value = next;
    }
}
fn finite_non_negative(value: f32) -> Option<f64> {
    (value.is_finite() && value >= 0.0).then_some(f64::from(value))
}
fn non_empty(value: String) -> Option<String> {
    (!value.trim().is_empty()).then_some(value)
}
fn now_utc_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_millis()).unwrap_or(i64::MAX)
        })
}
