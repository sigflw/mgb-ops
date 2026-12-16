use serde::Serialize;
/// Peak flow and configured threshold class for one MINI's 24-hour forecast window.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MiniFlowExceedance {
    pub mini_id: i64,
    pub peak_m3s: Option<f64>,
    pub peak_at: Option<chrono::NaiveDateTime>,
    pub hours: u8,
    pub return_period_years: Option<f64>,
    pub status: String,
}
