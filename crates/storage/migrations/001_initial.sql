CREATE TABLE race_sessions (
  id TEXT PRIMARY KEY, name TEXT NOT NULL, track_name TEXT NOT NULL,
  planned_start_utc_ms INTEGER NOT NULL, planned_end_utc_ms INTEGER NOT NULL,
  actual_start_utc_ms INTEGER, actual_end_utc_ms INTEGER,
  status TEXT NOT NULL CHECK(status IN ('planned','active','finished')),
  updated_at_utc_ms INTEGER NOT NULL
);
CREATE TABLE team_cars (
  id TEXT PRIMARY KEY, race_session_id TEXT NOT NULL REFERENCES race_sessions(id),
  car_number TEXT NOT NULL, car_model TEXT NOT NULL
);
CREATE TABLE drivers (
  id TEXT PRIMARY KEY, display_name TEXT NOT NULL, short_name TEXT NOT NULL
);
CREATE TABLE devices (
  id TEXT PRIMARY KEY, display_name TEXT NOT NULL,
  first_seen_utc_ms INTEGER NOT NULL, last_seen_utc_ms INTEGER NOT NULL
);
CREATE TABLE telemetry_sources (
  id TEXT PRIMARY KEY, device_id TEXT NOT NULL REFERENCES devices(id),
  game TEXT NOT NULL, instance_name TEXT NOT NULL, source_epoch INTEGER NOT NULL,
  capabilities_json TEXT NOT NULL
);
CREATE TABLE stints (
  id TEXT PRIMARY KEY, race_session_id TEXT NOT NULL REFERENCES race_sessions(id),
  team_car_id TEXT NOT NULL REFERENCES team_cars(id), driver_id TEXT NOT NULL REFERENCES drivers(id),
  ordinal INTEGER NOT NULL, actual_start_utc_ms INTEGER, actual_end_utc_ms INTEGER,
  strategy TEXT NOT NULL, UNIQUE(race_session_id, team_car_id, ordinal)
);
CREATE TABLE laps (
  id TEXT PRIMARY KEY, race_session_id TEXT NOT NULL REFERENCES race_sessions(id),
  team_car_id TEXT NOT NULL REFERENCES team_cars(id), stint_id TEXT NOT NULL REFERENCES stints(id),
  driver_id TEXT NOT NULL REFERENCES drivers(id), telemetry_source_id TEXT NOT NULL REFERENCES telemetry_sources(id),
  logical_lap_number INTEGER NOT NULL, stint_lap_number INTEGER NOT NULL,
  completed_at_utc_ms INTEGER NOT NULL, lap_time_ms INTEGER,
  fuel_used_milliliters INTEGER, fuel_remaining_milliliters INTEGER,
  classification TEXT NOT NULL, data_quality_json TEXT NOT NULL,
  UNIQUE(race_session_id, team_car_id, logical_lap_number)
);
CREATE TABLE schedule_entries (
  id TEXT PRIMARY KEY, race_session_id TEXT NOT NULL REFERENCES race_sessions(id),
  team_car_id TEXT NOT NULL REFERENCES team_cars(id), driver_id TEXT NOT NULL REFERENCES drivers(id),
  stint_ordinal INTEGER NOT NULL, planned_start_utc_ms INTEGER NOT NULL,
  predicted_start_utc_ms INTEGER, actual_start_utc_ms INTEGER,
  planned_end_utc_ms INTEGER NOT NULL, predicted_end_utc_ms INTEGER, actual_end_utc_ms INTEGER,
  planned_laps INTEGER NOT NULL, predicted_laps INTEGER, completed_laps INTEGER NOT NULL DEFAULT 0,
  strategy TEXT NOT NULL, status TEXT NOT NULL,
  UNIQUE(race_session_id, team_car_id, stint_ordinal)
);
CREATE TABLE domain_events (
  event_id TEXT PRIMARY KEY, schema_version INTEGER NOT NULL, kind TEXT NOT NULL,
  occurred_at_utc_ms INTEGER NOT NULL, race_session_id TEXT NOT NULL REFERENCES race_sessions(id),
  team_car_id TEXT, source_device_id TEXT NOT NULL, payload_json TEXT NOT NULL
);
CREATE TABLE app_settings (
  namespace TEXT NOT NULL, key TEXT NOT NULL, value_json TEXT NOT NULL,
  updated_at_utc_ms INTEGER NOT NULL, PRIMARY KEY(namespace, key)
);
CREATE TRIGGER domain_events_no_update BEFORE UPDATE ON domain_events BEGIN SELECT RAISE(ABORT, 'domain_events are append-only'); END;
CREATE TRIGGER domain_events_no_delete BEFORE DELETE ON domain_events BEGIN SELECT RAISE(ABORT, 'domain_events are append-only'); END;
