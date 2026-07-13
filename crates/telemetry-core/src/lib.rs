use domain::{LapClassification, PitState, TelemetryFrame, TelemetrySourceId};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletedLapObservation {
    pub logical_lap_number: u32,
    pub lap_time_ms: Option<u32>,
    pub classification: LapClassification,
}

#[derive(Debug, Default)]
pub struct LapTracker {
    logical_completed_laps: u32,
    source_id: Option<TelemetrySourceId>,
    source_baseline_laps: Option<u32>,
    last_source_laps: Option<u32>,
}

impl LapTracker {
    #[must_use]
    pub const fn with_logical_laps(logical_completed_laps: u32) -> Self {
        Self {
            logical_completed_laps,
            source_id: None,
            source_baseline_laps: None,
            last_source_laps: None,
        }
    }

    #[must_use]
    pub const fn logical_completed_laps(&self) -> u32 {
        self.logical_completed_laps
    }

    pub fn observe(&mut self, frame: &TelemetryFrame) -> Option<CompletedLapObservation> {
        let local_laps = frame.session.source_local_completed_laps?;
        if self.source_id != Some(frame.source_id) {
            self.source_id = Some(frame.source_id);
            self.source_baseline_laps = Some(local_laps);
            self.last_source_laps = Some(local_laps);
            return None;
        }
        let previous = self.last_source_laps.replace(local_laps)?;
        if local_laps <= previous {
            return None;
        }
        self.logical_completed_laps = self.logical_completed_laps.saturating_add(1);
        let classification = match frame.pit_state {
            PitState::PitLane | PitState::PitBox => LapClassification::InLap,
            PitState::Track if self.logical_completed_laps == 1 => LapClassification::FirstLap,
            PitState::Track => LapClassification::Normal,
        };
        Some(CompletedLapObservation {
            logical_lap_number: self.logical_completed_laps,
            lap_time_ms: frame.session.previous_lap_time_ms,
            classification,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::{DataQuality, SessionState, TyreState, VehicleState};

    fn frame(source_id: TelemetrySourceId, local_laps: u32) -> TelemetryFrame {
        TelemetryFrame {
            source_id,
            sequence: u64::from(local_laps),
            captured_at_utc_ms: 0,
            vehicle: VehicleState {
                speed_kph: None,
                fuel_liters: None,
                engine_rpm: None,
                gear: None,
            },
            tyres: TyreState {
                temperature_celsius: [None; 4],
                pressure_psi: [None; 4],
            },
            session: SessionState {
                track_name: None,
                car_model: None,
                source_local_completed_laps: Some(local_laps),
                current_lap_time_ms: None,
                previous_lap_time_ms: Some(138_000),
            },
            pit_state: PitState::Track,
            data_quality: DataQuality::default(),
        }
    }

    #[test]
    fn new_source_does_not_reset_or_inflate_team_total() {
        let first = TelemetrySourceId::new();
        let second = TelemetrySourceId::new();
        let mut tracker = LapTracker::with_logical_laps(83);
        assert!(tracker.observe(&frame(first, 83)).is_none());
        assert_eq!(
            tracker
                .observe(&frame(first, 84))
                .unwrap()
                .logical_lap_number,
            84
        );
        assert!(tracker.observe(&frame(second, 2)).is_none());
        assert_eq!(tracker.logical_completed_laps(), 84);
        assert_eq!(
            tracker
                .observe(&frame(second, 3))
                .unwrap()
                .logical_lap_number,
            85
        );
    }

    #[test]
    fn duplicate_source_lap_is_ignored() {
        let source = TelemetrySourceId::new();
        let mut tracker = LapTracker::default();
        assert!(tracker.observe(&frame(source, 0)).is_none());
        assert!(tracker.observe(&frame(source, 1)).is_some());
        assert!(tracker.observe(&frame(source, 1)).is_none());
        assert_eq!(tracker.logical_completed_laps(), 1);
    }
}
