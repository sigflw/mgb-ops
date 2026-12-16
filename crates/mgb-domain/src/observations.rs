use chrono::{Datelike, NaiveDateTime, Timelike};
use serde::{Deserialize, Serialize};
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObservationError(pub String);
impl std::fmt::Display for ObservationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for ObservationError {}
pub fn error(message: impl Into<String>) -> ObservationError {
    ObservationError(message.into())
}
pub fn validate_time(value: NaiveDateTime, context: &str) -> Result<(), ObservationError> {
    if value.nanosecond() != 0 || value.year() < 0 || value.year() > 9999 {
        return Err(error(format!(
            "{context}: timestamp must have whole seconds and a four-digit year"
        )));
    }
    Ok(())
}
pub fn nonempty(value: &str, context: &str) -> Result<(), ObservationError> {
    if value.trim().is_empty() {
        Err(error(format!("{context}: empty value")))
    } else {
        Ok(())
    }
}
pub fn finite(value: f64, context: &str) -> Result<(), ObservationError> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(error(format!("{context}: nonfinite value")))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Station {
    pub station_id: String,
    pub provider_code: String,
    pub station_code: String,
    pub name: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservationSeries {
    pub series_id: String,
    pub station_id: String,
    pub variable: String,
    pub state: String,
    pub unit: String,
    pub interval_seconds: Option<i64>,
    pub created_at: NaiveDateTime,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub enum ObservationValue {
    RainMm(f64),
    FlowM3s(f64),
    LevelCm(i32),
}
pub type ProviderSamples = Vec<(NaiveDateTime, ObservationValue)>;
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ObservationSample {
    pub series_id: String,
    pub observed_at: NaiveDateTime,
    pub value: Option<ObservationValue>,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReplacementKind {
    Point,
    Period,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(into = "ReplacementRecord", try_from = "ReplacementRecord")]
pub struct ObservationReplacement {
    pub replacement_id: String,
    pub station_id: String,
    pub variable: String,
    pub kind: ReplacementKind,
    pub start_at: NaiveDateTime,
    pub end_at: Option<NaiveDateTime>,
    pub value: Option<f64>,
    #[serde(default)]
    pub reason: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ReplacementRecord {
    replacement_id: String,
    station_id: String,
    variable: String,
    kind: ReplacementKind,
    start_at: NaiveDateTime,
    end_at: Option<NaiveDateTime>,
    #[serde(default)]
    reason: String,
    action: ReplacementAction,
    #[serde(skip_serializing_if = "Option::is_none")]
    value: Option<f64>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum ReplacementAction {
    Exclude,
    Replace,
}
impl From<ObservationReplacement> for ReplacementRecord {
    fn from(v: ObservationReplacement) -> Self {
        Self {
            replacement_id: v.replacement_id,
            station_id: v.station_id,
            variable: v.variable,
            kind: v.kind,
            start_at: v.start_at,
            end_at: v.end_at,
            reason: v.reason,
            action: if v.value.is_some() {
                ReplacementAction::Replace
            } else {
                ReplacementAction::Exclude
            },
            value: v.value,
        }
    }
}
impl TryFrom<ReplacementRecord> for ObservationReplacement {
    type Error = String;
    fn try_from(v: ReplacementRecord) -> Result<Self, String> {
        if !matches!(
            (&v.action, v.value),
            (ReplacementAction::Exclude, None) | (ReplacementAction::Replace, Some(_))
        ) {
            return Err("exclude must omit a value; replace requires a value".into());
        }
        Ok(Self {
            replacement_id: v.replacement_id,
            station_id: v.station_id,
            variable: v.variable,
            kind: v.kind,
            start_at: v.start_at,
            end_at: v.end_at,
            reason: v.reason,
            value: v.value,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct StationOffset {
    pub station_id: String,
    pub mini_id: i64,
    pub offset_m: f64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObservationInputs {
    pub stations: Vec<Station>,
    pub series: Vec<ObservationSeries>,
    pub samples: Vec<ObservationSample>,
    pub replacements: Vec<ObservationReplacement>,
    #[serde(default, skip_serializing_if = "std::collections::BTreeSet::is_empty")]
    pub excluded_rain: std::collections::BTreeSet<(String, NaiveDateTime)>,
}
/// Source identity and request provenance associated with an observation registration.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ObservationProvenance {
    pub provider: String,
    pub station_id: String,
    pub variables: Vec<String>,
    pub request_start: Option<chrono::NaiveDate>,
    pub request_end: Option<chrono::NaiveDate>,
    pub reference_time: String,
    pub source_kind: String,
    pub sha256: String,
    pub byte_length: u64,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObservationBatch {
    pub stations: Vec<Station>,
    pub series: Vec<ObservationSeries>,
    pub samples: Vec<ObservationSample>,
    pub replacements: Vec<ObservationReplacement>,
    pub offsets: Vec<StationOffset>,
}
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ObservationSelection {
    pub provider_codes: Vec<String>,
    pub station_ids: Vec<String>,
}

pub fn validate_replacement(r: &ObservationReplacement) -> Result<(), ObservationError> {
    validate_time(r.start_at, &r.replacement_id)?;
    if let Some(end) = r.end_at {
        validate_time(end, &r.replacement_id)?;
    }
    nonempty(&r.replacement_id, "replacement ID")?;
    nonempty(&r.station_id, "replacement station")?;
    if !matches!(r.variable.as_str(), "rain" | "flow" | "level")
        || (r.kind == ReplacementKind::Point && r.end_at.is_some())
        || r.end_at.is_some_and(|end| end <= r.start_at)
    {
        return Err(error(format!(
            "replacement {}: invalid bounds or variable",
            r.replacement_id
        )));
    }
    if let Some(v) = r.value {
        finite(v, &format!("replacement {}", r.replacement_id))?;
    }
    Ok(())
}
