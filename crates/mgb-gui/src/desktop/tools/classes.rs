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
        egui::ScrollArea::both().max_height(260.).show(ui, |ui| {
            egui::Grid::new("class-map").striped(true).show(ui, |ui| {
                ui.label("BLC");
                ui.label(text(pt, "Soil", "Solo"));
                ui.label(text(pt, "Vegetation", "Vegetação"));
                ui.label(text(pt, "Raster codes", "Códigos do raster"));
                ui.end_row();
                let len = rows.len();
                for (i, row) in rows.iter_mut().enumerate() {
                    ui.label((i + 1).to_string());
                    ui.add(egui::TextEdit::singleline(&mut row.name).desired_width(95.));
                    ui.add(
                        egui::TextEdit::singleline(&mut row.vegetation)
                            .hint_text(&row.name)
                            .desired_width(95.),
                    );
                    ui.add(egui::TextEdit::singleline(&mut row.codes).desired_width(150.));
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
                    ui.end_row();
                }
            });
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
        let map = parse(rows);
        if *rows != before {
            editor.pending = Some(before);
            editor.finish(Ok(Effect::Changed(1)), pt);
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
