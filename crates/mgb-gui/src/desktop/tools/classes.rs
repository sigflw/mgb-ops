use super::{Editor, Effect, SoilCalibration, Ui, egui, pick, save_file, text};
use mgb_ops::app::{ClassMap, RasterClass, read_class_map, save_class_map};

#[derive(Clone, Default, PartialEq)]
struct Row {
    name: String,
    codes: String,
    vegetation: String,
}

fn parse(rows: &[Row]) -> Result<ClassMap, String> {
    let classes = rows
        .iter()
        .enumerate()
        .map(|(index, row)| {
            if row.codes.trim().is_empty() {
                return Err(format!("BLC {}: enter at least one raster code", index + 1));
            }
            let values = row
                .codes
                .split(',')
                .map(|code| {
                    code.trim()
                        .parse::<i32>()
                        .map_err(|_| format!("BLC {}: invalid Int32 code {code:?}", index + 1))
                })
                .collect::<Result<_, _>>()?;
            Ok(RasterClass {
                name: row.name.clone(),
                vegetation: (!row.vegetation.is_empty()).then(|| row.vegetation.clone()),
                values,
            })
        })
        .collect::<Result<_, String>>()?;
    ClassMap::new(classes)
}

#[derive(Default)]
pub(super) struct ClassEditor(Editor<Vec<Row>>);

impl ClassEditor {
    pub(super) fn show(
        &mut self,
        ui: &mut Ui,
        pt: bool,
        soil: Option<&SoilCalibration>,
    ) -> Option<ClassMap> {
        let editor = &mut self.0;
        editor.poll(pt);
        if editor.job.is_some() {
            ui.spinner();
            return None;
        }
        ui.label(text(pt,"One row per BLC, in soil and vegetation order. Separate raster codes with commas.","Uma linha por BLC, na ordem do solo e da vegetação. Separe os códigos do raster por vírgulas."));
        if ui
            .button(text(pt, "Open class map…", "Abrir mapa de classes…"))
            .clicked()
            && let Some(path) = pick(ui.ctx(), "class-open", "TOML", &["toml"])
        {
            editor.start(ui, move |data| {
                let map = read_class_map(&path)?;
                *data = Some(
                    map.classes()
                        .iter()
                        .map(|class| Row {
                            name: class.name.clone(),
                            vegetation: class.vegetation.clone().unwrap_or_default(),
                            codes: class
                                .values
                                .iter()
                                .map(i32::to_string)
                                .collect::<Vec<_>>()
                                .join(", "),
                        })
                        .collect(),
                );
                Ok(Effect::Opened(Some(path)))
            });
            return None;
        }
        if let Some(path) = &editor.source {
            ui.label(path.display().to_string());
        }
        editor.history(ui, pt);
        let rows = editor.data.get_or_insert_with(Vec::new);
        let before = rows.clone();
        if let Some(soil) = soil
            && ui
                .button(text(pt, "Start from soil labels", "Usar nomes do solo"))
                .clicked()
        {
            *rows = soil
                .classes()
                .iter()
                .map(|class| Row {
                    name: class.name.clone(),
                    codes: String::new(),
                    vegetation: String::new(),
                })
                .collect();
        }
        let mut swap = None;
        let mut remove = None;
        egui::ScrollArea::vertical()
            .max_height(300.)
            .show(ui, |ui| {
                let len = rows.len();
                for (i, row) in rows.iter_mut().enumerate() {
                    ui.push_id(i, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.strong(format!("BLC {:02}", i + 1));
                            if ui.add_enabled(i > 0, egui::Button::new("↑")).clicked() {
                                swap = Some((i, i - 1));
                            }
                            if ui
                                .add_enabled(i + 1 < len, egui::Button::new("↓"))
                                .clicked()
                            {
                                swap = Some((i, i + 1));
                            }
                            if ui.small_button(text(pt, "Remove", "Excluir")).clicked() {
                                remove = Some(i);
                            }
                        });
                        ui.columns(2, |cols| {
                            cols[0].label(text(pt, "Soil", "Solo"));
                            cols[0].add(
                                egui::TextEdit::singleline(&mut row.name)
                                    .desired_width(f32::INFINITY),
                            );
                            cols[1].label(text(pt, "Vegetation", "Vegetação"));
                            cols[1].add(
                                egui::TextEdit::singleline(&mut row.vegetation)
                                    .hint_text(&row.name)
                                    .desired_width(f32::INFINITY),
                            );
                        });
                        ui.label(text(pt, "Raster codes", "Códigos do raster"));
                        ui.add(
                            egui::TextEdit::singleline(&mut row.codes)
                                .desired_width(f32::INFINITY)
                                .hint_text("3, 9"),
                        );
                        ui.separator();
                    });
                }
            });
        if let Some((i, j)) = swap {
            rows.swap(i, j);
        }
        if let Some(i) = remove {
            rows.remove(i);
        }
        if rows.len() < 100
            && ui
                .button(text(pt, "Add class", "Adicionar classe"))
                .clicked()
        {
            rows.push(Row::default());
        }
        let empty = rows.is_empty();
        let map = parse(rows);
        if *rows != before {
            editor.pending = Some(before);
            editor.finish(Ok(Effect::Changed(1)), pt);
            editor.status.clear();
        }
        if editor.dirty {
            ui.label(text(pt, "Unsaved changes", "Alterações não salvas"));
        }
        if let Some(path) = &editor.saved {
            ui.label(path.display().to_string());
        }
        if !editor.status.is_empty() {
            ui.label(&editor.status);
        }
        if empty {
            return None;
        }
        let map = match map {
            Ok(map) => map,
            Err(e) => {
                ui.label(e);
                return None;
            }
        };
        if ui
            .button(text(
                pt,
                "Save class map as…",
                "Salvar mapa de classes como…",
            ))
            .clicked()
            && let Some(path) = save_file(ui.ctx(), "class-export", "classes.toml")
        {
            editor.start(ui, move |_| {
                save_class_map(&path, &map)?;
                Ok(Effect::Saved(path))
            });
            return None;
        }
        if ui
            .button(text(
                pt,
                "New soil parameters from map",
                "Novos parâmetros de solo pelo mapa",
            ))
            .clicked()
        {
            return Some(map);
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn edits_preserve_code_groups_and_row_order() {
        let mut rows = [
            Row {
                name: "A".into(),
                vegetation: "X".into(),
                codes: "42, -1".into(),
            },
            Row {
                name: "B".into(),
                vegetation: String::new(),
                codes: "0".into(),
            },
        ];
        rows.swap(0, 1);
        let map = parse(&rows).unwrap();
        assert_eq!(map.position(-1), Some(2));
        assert_eq!(map.classes()[1].vegetation_label(), "X");
        assert_eq!(map.position(0), Some(1));
        rows[1].codes = "0".into();
        assert!(parse(&rows).is_err());
        rows[1].codes = "1,".into();
        assert!(parse(&rows).is_err());
    }
}
