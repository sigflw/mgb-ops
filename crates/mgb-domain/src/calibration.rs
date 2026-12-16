use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct CalibrationGeometryRow {
    pub cat_id: usize,
    pub mini: usize,
    pub longitude: f64,
    pub latitude: f64,
    pub subbasin: usize,
    pub area: f64,
    pub upstream_area: f64,
    pub river_length: f64,
    pub river_slope: f64,
    pub longest_length: f64,
    pub longest_slope: f64,
    pub downstream: i64,
    pub order: usize,
    pub hdr: usize,
    pub width: f64,
    pub depth: f64,
    pub manning: f64,
    pub blocks: Vec<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct HydrologicClass {
    pub name: String,
    pub description: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SoilWatershed {
    pub id: usize,
    pub classes: Vec<[f64; 8]>,
    pub coefficients: [f64; 4],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GeometryField {
    Area,
    UpstreamArea,
    RiverLength,
    RiverSlope,
    LongestLength,
    LongestSlope,
    Downstream,
    Order,
    Hdr,
    Width,
    Depth,
    Manning,
    Block(usize),
}
