use domain::LapClassification;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum StrategyError {
    #[error("no eligible values")]
    NoEligibleValues,
    #[error("value must be finite and positive")]
    InvalidValue,
}

#[derive(Debug, Clone, Copy)]
pub struct LapMetric {
    pub lap_time_ms: Option<u32>,
    pub fuel_used_liters: Option<f64>,
    pub classification: LapClassification,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleTimes {
    pub planned_utc_ms: i64,
    pub predicted_utc_ms: Option<i64>,
    pub actual_utc_ms: Option<i64>,
}

pub fn average_fuel_liters(laps: &[LapMetric]) -> Result<f64, StrategyError> {
    let values: Vec<f64> = laps
        .iter()
        .filter(|lap| lap.classification.eligible_for_fuel())
        .filter_map(|lap| lap.fuel_used_liters)
        .filter(|value| value.is_finite() && *value > 0.0)
        .collect();
    if values.is_empty() {
        return Err(StrategyError::NoEligibleValues);
    }
    Ok(values.iter().sum::<f64>() / values.len() as f64)
}

pub fn median_lap_time_ms(laps: &[LapMetric]) -> Result<u32, StrategyError> {
    let mut values: Vec<u32> = laps
        .iter()
        .filter(|lap| lap.classification.eligible_for_pace())
        .filter_map(|lap| lap.lap_time_ms)
        .filter(|value| *value > 0)
        .collect();
    if values.is_empty() {
        return Err(StrategyError::NoEligibleValues);
    }
    values.sort_unstable();
    let middle = values.len() / 2;
    if values.len().is_multiple_of(2) {
        Ok(((u64::from(values[middle - 1]) + u64::from(values[middle])) / 2) as u32)
    } else {
        Ok(values[middle])
    }
}

pub fn drivable_laps(
    fuel_liters: f64,
    average_liters_per_lap: f64,
    reserve_liters: f64,
) -> Result<u32, StrategyError> {
    if !fuel_liters.is_finite()
        || !average_liters_per_lap.is_finite()
        || !reserve_liters.is_finite()
        || average_liters_per_lap <= 0.0
        || fuel_liters < 0.0
        || reserve_liters < 0.0
    {
        return Err(StrategyError::InvalidValue);
    }
    Ok(((fuel_liters - reserve_liters).max(0.0) / average_liters_per_lap).floor() as u32)
}

pub fn safety_reserve_liters(
    average_liters_per_lap: f64,
    reserve_laps: f64,
    fixed_reserve_liters: f64,
) -> Result<f64, StrategyError> {
    if !average_liters_per_lap.is_finite()
        || !reserve_laps.is_finite()
        || !fixed_reserve_liters.is_finite()
        || average_liters_per_lap <= 0.0
        || reserve_laps < 0.0
        || fixed_reserve_liters < 0.0
    {
        return Err(StrategyError::InvalidValue);
    }
    Ok(average_liters_per_lap * reserve_laps + fixed_reserve_liters)
}

#[cfg(test)]
mod tests {
    use super::*;
    use domain::LapClassification::{Invalid, Normal, PitLane};

    fn metric(time: u32, fuel: f64, classification: LapClassification) -> LapMetric {
        LapMetric {
            lap_time_ms: Some(time),
            fuel_used_liters: Some(fuel),
            classification,
        }
    }

    #[test]
    fn median_excludes_invalid_laps() {
        let laps = [
            metric(138_000, 2.6, Normal),
            metric(500_000, 9.0, Invalid),
            metric(140_000, 2.7, Normal),
        ];
        assert_eq!(median_lap_time_ms(&laps), Ok(139_000));
    }

    #[test]
    fn fuel_average_excludes_pit_lane() {
        let laps = [
            metric(138_000, 2.5, Normal),
            metric(180_000, 5.0, PitLane),
            metric(139_000, 2.7, Normal),
        ];
        assert!((average_fuel_liters(&laps).unwrap() - 2.6).abs() < 1e-9);
    }

    #[test]
    fn computes_reserve_and_drivable_laps() {
        assert!((safety_reserve_liters(2.6, 1.5, 1.0).unwrap() - 4.9).abs() < 1e-9);
        assert_eq!(drivable_laps(70.0, 2.6, 4.9), Ok(25));
    }

    #[test]
    fn schedule_times_remain_separate() {
        let times = ScheduleTimes {
            planned_utc_ms: 100,
            predicted_utc_ms: Some(120),
            actual_utc_ms: Some(125),
        };
        assert_eq!(
            (
                times.planned_utc_ms,
                times.predicted_utc_ms,
                times.actual_utc_ms
            ),
            (100, Some(120), Some(125))
        );
    }
}
