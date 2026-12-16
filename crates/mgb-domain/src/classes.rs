//! Ordered correspondence between categorical raster values and model BLC columns.
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RasterClass {
    pub name: String,
    pub values: Vec<i32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vegetation: Option<String>,
}

impl RasterClass {
    pub fn vegetation_label(&self) -> &str {
        self.vegetation.as_deref().unwrap_or(&self.name)
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Definition {
    classes: Vec<RasterClass>,
}

/// Class positions are one-based, in the same order as soil and vegetation rows.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(try_from = "Definition")]
pub struct ClassMap {
    classes: Vec<RasterClass>,
    #[serde(skip)]
    lookup: BTreeMap<i32, usize>,
}
impl TryFrom<Definition> for ClassMap {
    type Error = String;
    fn try_from(value: Definition) -> Result<Self, String> {
        Self::new(value.classes)
    }
}

impl ClassMap {
    pub fn new(classes: Vec<RasterClass>) -> Result<Self, String> {
        if !(1..=100).contains(&classes.len()) {
            return Err("Expected 1 to 100 model classes".into());
        }
        let mut names = BTreeSet::new();
        let mut vegetation_labels = BTreeSet::new();
        let mut lookup = BTreeMap::new();
        for (index, class) in classes.iter().enumerate() {
            let name = &class.name;
            if !(1..=9).contains(&name.len()) || !name.bytes().all(|c| c.is_ascii_graphic()) {
                return Err(format!(
                    "Class {} needs a 1–9 character printable ASCII name without spaces",
                    index + 1
                ));
            }
            if !names.insert(name) {
                return Err(format!("Duplicate class name {name}"));
            }
            let label = class.vegetation_label();
            if !(1..=10).contains(&label.len()) || !label.bytes().all(|c| c.is_ascii_graphic()) {
                return Err(format!(
                    "Class {name} needs a 1–10 character printable ASCII vegetation label without spaces"
                ));
            }
            if !vegetation_labels.insert(label) {
                return Err(format!("Duplicate vegetation label {label}"));
            }
            if class.values.is_empty() {
                return Err(format!("Class {name} has no raster values"));
            }
            for &value in &class.values {
                if let Some(previous) = lookup.insert(value, index + 1) {
                    return Err(format!(
                        "Raster value {value} assigned twice (classes {previous} and {})",
                        index + 1
                    ));
                }
            }
        }
        Ok(Self { classes, lookup })
    }
    pub fn classes(&self) -> &[RasterClass] {
        &self.classes
    }
    pub fn position(&self, value: i32) -> Option<usize> {
        self.lookup.get(&value).copied()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mapping_rejects_ambiguous_or_unusable_definitions() {
        for text in [
            r#"{"classes":[]}"#,
            r#"{"classes":[{"name":"A","values":[0],"vegetation":"B"},{"name":"B","values":[1]}]}"#,
            r#"{"classes":[{"name":"A","values":[0],"vegetation":"12345678901"}]}"#,
            r#"{"classes":[{"name":"Forest","values":[]}]}"#,
            r#"{"classes":[{"name":"Too long name","values":[1]}]}"#,
            r#"{"classes":[{"name":"Forest","values":[1,1]}]}"#,
            r#"{"classes":[{"name":"A","values":[1]},{"name":"B","values":[1]}]}"#,
            r#"{"classes":[{"name":"A","values":[1]},{"name":"A","values":[2]}]}"#,
        ] {
            assert!(serde_json::from_str::<ClassMap>(text).is_err(), "{text}");
        }
    }
}
