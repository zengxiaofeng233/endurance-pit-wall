use crate::TelemetryError;

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AcPhysics {
    pub packet_id: i32,
    pub gas: f32,
    pub brake: f32,
    pub fuel_liters: f32,
    pub gear: i32,
    pub engine_rpm: i32,
    pub steer_angle: f32,
    pub speed_kph: f32,
    pub velocity: [f32; 3],
    pub acceleration_g: [f32; 3],
    pub wheel_slip: [f32; 4],
    pub wheel_load: [f32; 4],
    pub wheel_pressure: [f32; 4],
    pub wheel_angular_speed: [f32; 4],
    pub tyre_wear: [f32; 4],
    pub tyre_dirty_level: [f32; 4],
    pub tyre_core_temperature_celsius: [f32; 4],
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AcGraphics {
    pub packet_id: i32,
    pub status: i32,
    pub session: i32,
    pub current_time: [u16; 15],
    pub last_time: [u16; 15],
    pub best_time: [u16; 15],
    pub split: [u16; 15],
    pub completed_laps: i32,
    pub position: i32,
    pub current_time_ms: i32,
    pub last_time_ms: i32,
    pub best_time_ms: i32,
    pub session_time_left_ms: f32,
    pub distance_traveled_meters: f32,
    pub is_in_pit: i32,
    pub current_sector_index: i32,
    pub last_sector_time_ms: i32,
    pub number_of_laps: i32,
    pub tyre_compound: [u16; 33],
}

#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AcStatic {
    pub sm_version: [u16; 15],
    pub ac_version: [u16; 15],
    pub number_of_sessions: i32,
    pub number_of_cars: i32,
    pub car_model: [u16; 33],
    pub track: [u16; 33],
    pub player_name: [u16; 33],
    pub player_surname: [u16; 33],
    pub player_nickname: [u16; 33],
    pub sector_count: i32,
    pub max_torque_nm: f32,
    pub max_power_watts: f32,
    pub max_engine_rpm: i32,
    pub max_fuel_liters: f32,
}

pub fn decode_utf16(input: &[u16]) -> Result<String, TelemetryError> {
    let end = input
        .iter()
        .position(|unit| *unit == 0)
        .unwrap_or(input.len());
    String::from_utf16(&input[..end]).map_err(|_| TelemetryError::InvalidUtf16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::mem::{offset_of, size_of};

    #[test]
    fn utf16_stops_at_nul_and_preserves_chinese() {
        let input = ['赛' as u16, '车' as u16, 0, 'X' as u16];
        assert_eq!(decode_utf16(&input).unwrap(), "赛车");
    }

    #[test]
    fn utf16_supports_unterminated_buffers() {
        assert_eq!(decode_utf16(&[65, 67]).unwrap(), "AC");
    }

    #[test]
    fn utf16_rejects_unpaired_surrogates() {
        assert!(matches!(
            decode_utf16(&[0xD800, 0]),
            Err(TelemetryError::InvalidUtf16)
        ));
    }

    #[test]
    fn physics_prefix_layout_matches_shared_file_out() {
        assert_eq!(offset_of!(AcPhysics, packet_id), 0);
        assert_eq!(offset_of!(AcPhysics, fuel_liters), 12);
        assert_eq!(offset_of!(AcPhysics, speed_kph), 28);
        assert_eq!(offset_of!(AcPhysics, tyre_core_temperature_celsius), 152);
        assert_eq!(size_of::<AcPhysics>(), 168);
    }

    #[test]
    fn graphics_prefix_layout_is_stable() {
        assert_eq!(offset_of!(AcGraphics, completed_laps), 132);
        assert_eq!(offset_of!(AcGraphics, current_time_ms), 140);
        assert_eq!(offset_of!(AcGraphics, tyre_compound), 176);
        assert_eq!(size_of::<AcGraphics>(), 244);
    }

    #[test]
    fn static_prefix_layout_is_stable() {
        assert_eq!(offset_of!(AcStatic, number_of_sessions), 60);
        assert_eq!(offset_of!(AcStatic, car_model), 68);
        assert_eq!(offset_of!(AcStatic, max_fuel_liters), 416);
        assert_eq!(size_of::<AcStatic>(), 420);
    }
}
