use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrecipitationQcPolicy {
    pub high_threshold_mm: f64,
    pub sequence_lower_mm: f64,
    pub sequence_upper_mm: f64,
    pub sequence_min_length: usize,
}
impl Default for PrecipitationQcPolicy {
    fn default() -> Self {
        Self {
            high_threshold_mm: 50.0,
            sequence_lower_mm: 0.0,
            sequence_upper_mm: 1.0,
            sequence_min_length: 5,
        }
    }
}
/// An ordered edit to hourly rainfall on the workspace grid.
/// The bounding box selects output cell centres; the transform samples the
/// previous grid, so successive edits compose in their given order.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScenarioGridEdit {
    pub start: chrono::NaiveDateTime,
    pub end: chrono::NaiveDateTime,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bbox: Option<[f64; 4]>,
    #[serde(default = "default_scenario_multiplier")]
    pub multiplication_factor: f64,
    #[serde(default)]
    pub rotation_deg: f64,
    #[serde(default)]
    pub shift_lon_pixels: f64,
    #[serde(default)]
    pub shift_lat_pixels: f64,
}
fn default_scenario_multiplier() -> f64 {
    1.0
}

impl ScenarioGridEdit {
    pub fn validate(&self) -> Result<(), String> {
        use chrono::Timelike;
        if self.start >= self.end
            || [self.start, self.end]
                .iter()
                .any(|time| time.minute() != 0 || time.second() != 0 || time.nanosecond() != 0)
            || ![
                self.multiplication_factor,
                self.rotation_deg,
                self.shift_lon_pixels,
                self.shift_lat_pixels,
            ]
            .iter()
            .all(|v| v.is_finite())
            || self.multiplication_factor < 0.0
            || self.bbox.is_some_and(|b| {
                !b.iter().all(|v| v.is_finite())
                    || b[0] >= b[2]
                    || b[1] >= b[3]
                    || b[0] < -180.
                    || b[2] > 180.
                    || b[1] < -90.
                    || b[3] > 90.
            })
        {
            return Err("invalid scenario edit bounds or values".into());
        }
        Ok(())
    }
}
