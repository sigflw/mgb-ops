use super::ValueError;
pub use mgb_domain::forcing::{
    ForcingSelections, OutletFallback, PreparedAdditionalForcing, PreparedSite, PreparedWind,
    ReleaseExtrapolation, ReleaseExtrapolationMethod, ReservoirScheduleSample, ReservoirSchedules,
    RiverQuantity, RiverRole, RiverSample, RiverSampling, RiverSite, RiverSource, WindMapping,
    WindMissingPolicy, WindObservations, WindSample, WindVector, river_id,
};
use std::path::Path;
pub fn write_reservoir_schedules(
    path: &Path,
    schedules: &ReservoirSchedules,
) -> Result<(), ValueError> {
    schedules.validate()?;
    let contents = toml::to_string(schedules).map_err(|e| ValueError(e.to_string()))?;
    super::write_atomic(path, contents.as_bytes()).map_err(ValueError)
}

pub fn write_wind_observations(path: &Path, wind: &WindObservations) -> Result<(), ValueError> {
    wind.validate()?;
    let contents = toml::to_string(wind).map_err(|e| ValueError(e.to_string()))?;
    super::write_atomic(path, contents.as_bytes()).map_err(ValueError)
}

pub fn read_reservoir_schedules(path: &Path) -> Result<ReservoirSchedules, ValueError> {
    let contents = std::fs::read_to_string(path).map_err(|e| ValueError(e.to_string()))?;
    let schedules: ReservoirSchedules =
        toml::from_str(&contents).map_err(|e| ValueError(e.to_string()))?;
    schedules.validate()?;
    Ok(schedules)
}

pub fn read_wind_observations(path: &Path) -> Result<WindObservations, ValueError> {
    if std::fs::read(path)
        .map_err(|e| ValueError(e.to_string()))?
        .starts_with(b"\x89HDF")
    {
        return super::read_station_wind(path).map_err(ValueError);
    }
    let contents = std::fs::read_to_string(path).map_err(|e| ValueError(e.to_string()))?;
    let wind: WindObservations =
        toml::from_str(&contents).map_err(|e| ValueError(e.to_string()))?;
    wind.validate()?;
    Ok(wind)
}
#[cfg(test)]
mod persistence_tests {
    use super::*;
    use chrono::{Duration, NaiveDateTime};

    #[test]
    fn toml_roundtrip_preserves_missing_and_zero() {
        let dir = tempfile::tempdir().unwrap();
        let at = NaiveDateTime::parse_from_str("2026-01-01T00:00:00", "%Y-%m-%dT%H:%M:%S").unwrap();
        let wind = WindObservations {
            time_zone: "UTC".into(),
            samples: vec![
                WindSample {
                    series_id: "s".into(),
                    at,
                    wind: None,
                },
                WindSample {
                    series_id: "s".into(),
                    at: at + Duration::hours(1),
                    wind: Some(WindVector {
                        speed_mps: 0.0,
                        direction_degrees: 0.0,
                    }),
                },
            ],
        };
        let path = dir.path().join("wind.toml");
        write_wind_observations(&path, &wind).unwrap();
        assert_eq!(read_wind_observations(&path).unwrap(), wind);
        let schedule = ReservoirSchedules {
            time_zone: "UTC".into(),
            samples: vec![
                ReservoirScheduleSample {
                    series_id: "r".into(),
                    at,
                    flow_m3s: None,
                },
                ReservoirScheduleSample {
                    series_id: "r".into(),
                    at: at + Duration::hours(1),
                    flow_m3s: Some(0.0),
                },
            ],
        };
        let path = dir.path().join("reservoir.toml");
        write_reservoir_schedules(&path, &schedule).unwrap();
        assert_eq!(read_reservoir_schedules(&path).unwrap(), schedule);
    }
}
