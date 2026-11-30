use std::path::Path;

use eframe::egui;
use egui_extras::{Column, TableBuilder};
use egui_plot::{Plot, Points};
use serde_json::Value;

use crate::{AppState, Database, RunSummary};

const TITLE: &str = "Ideal Gas Law Explorer";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Plot,
    Data,
    Database,
}

struct Chart {
    x: String,
    y: String,
    points: Vec<[f64; 2]>,
}

struct Feedback {
    text: String,
    color: egui::Color32,
}

pub struct ThermoVizApp {
    state: AppState,
    tab: Tab,
    x_column: String,
    y_column: String,
    plot: Option<Chart>,
    runs: Vec<RunSummary>,
    selected_run: Option<i64>,
    description_open: bool,
    description: String,
    delete_open: bool,
    feedback: Option<Feedback>,
}

impl ThermoVizApp {
    pub fn new(database: Database) -> Self {
        let mut app = Self {
            state: AppState::new(database),
            tab: Tab::Plot,
            x_column: String::new(),
            y_column: String::new(),
            plot: None,
            runs: Vec::new(),
            selected_run: None,
            description_open: false,
            description: String::new(),
            delete_open: false,
            feedback: None,
        };
        app.refresh_runs();
        app
    }

    pub fn title(&self) -> &'static str {
        TITLE
    }

    fn message(&mut self, text: impl Into<String>, color: egui::Color32) {
        self.feedback = Some(Feedback {
            text: text.into(),
            color,
        });
    }

    fn success(&mut self, text: impl Into<String>) {
        self.message(text, egui::Color32::from_rgb(50, 160, 80));
    }

    fn warning(&mut self, text: impl Into<String>) {
        self.message(text, egui::Color32::from_rgb(220, 150, 30));
    }

    fn error(&mut self, text: impl Into<String>) {
        self.message(text, egui::Color32::from_rgb(220, 70, 70));
    }

    fn refresh_runs(&mut self) -> bool {
        match self.state.list_runs() {
            Ok(runs) => {
                self.runs = runs;
                if self.selected_run.is_some_and(|id| !self.runs.iter().any(|run| run.id == id)) {
                    self.selected_run = None;
                }
                true
            }
            Err(error) => {
                self.error(format!("Failed to refresh database runs: {error}"));
                false
            }
        }
    }

    fn reset_axes(&mut self) {
        let columns = self.state.dataset().map(|data| data.columns()).unwrap_or(&[]);
        self.x_column = columns.first().cloned().unwrap_or_default();
        self.y_column = columns.get(1).or_else(|| columns.first()).cloned().unwrap_or_default();
        self.plot = None;
    }

    fn import_selection(&mut self, path: Option<&Path>) {
        match self.state.load_dataset_selection(path) {
            Ok(false) => {}
            Ok(true) => {
                self.reset_axes();
                let rows = self.state.dataset().map_or(0, |data| data.shape().0);
                self.success(format!(
                    "Loaded {rows} rows from {}",
                    path.unwrap().display()
                ));
            }
            Err(error) => self.error(format!("Failed to load Excel file: {error}")),
        }
    }

    fn make_plot(&mut self) {
        if self.state.dataset().is_none() {
            self.warning("Load a dataset before plotting.");
            return;
        }
        if self.x_column.is_empty() || self.y_column.is_empty() {
            self.warning("Select X and Y columns before plotting.");
            return;
        }
        match self.state.plot_points(&self.x_column, &self.y_column) {
            Ok(points) => {
                self.plot = Some(Chart {
                    x: self.x_column.clone(),
                    y: self.y_column.clone(),
                    points,
                });
                self.tab = Tab::Plot;
                self.success("Plot updated.");
            }
            Err(error) => {
                self.plot = None;
                self.error(format!("Failed to plot data: {error}"));
            }
        }
    }

    fn save_description(&mut self, description: &str) {
        match self.state.save_current(Some(description)) {
            Ok(Some(id)) => {
                if self.refresh_runs() {
                    self.success(format!("Saved run {id} to the database."));
                } else if let Some(feedback) = &mut self.feedback {
                    feedback.text = format!("Run {id} was saved. {}", feedback.text);
                }
            }
            Ok(None) => {}
            Err(error) => self.error(format!("Failed to save run to database: {error}")),
        }
    }

    fn load_selected(&mut self) {
        let Some(id) = self.selected_run else {
            self.warning("Select a run to load.");
            return;
        };
        match self.state.load_run(id) {
            Ok(()) => {
                self.reset_axes();
                self.success(format!("Loaded run {id} from the database."));
            }
            Err(error) => self.error(format!("Failed to load run {id}: {error}")),
        }
    }

    fn delete_selected(&mut self, confirmed: bool) {
        if !confirmed {
            return;
        }
        let Some(id) = self.selected_run else {
            self.warning("Select a run to delete.");
            return;
        };
        match self.state.delete_run(id, true) {
            Ok(Some(true)) => {
                if self.state.dataset().is_none() {
                    self.reset_axes();
                }
                if self.refresh_runs() {
                    self.success(format!("Deleted run {id}."));
                } else if let Some(feedback) = &mut self.feedback {
                    feedback.text = format!("Run {id} was deleted. {}", feedback.text);
                }
            }
            Ok(Some(false)) => {
                if self.refresh_runs() {
                    self.warning(format!("Run {id} no longer exists."));
                }
            }
            Ok(None) => {}
            Err(error) => self.error(format!("Failed to delete run {id}: {error}")),
        }
    }

    fn controls(&mut self, ui: &mut egui::Ui) {
        ui.horizontal_wrapped(|ui| {
            if ui.button("Load Excel File").clicked() {
                let path = rfd::FileDialog::new()
                    .add_filter("Excel files", &["xlsx", "xls"])
                    .pick_file();
                self.import_selection(path.as_deref());
            }
            if ui.button("Save to Database").clicked() {
                if self.state.dataset().is_some() {
                    self.description.clear();
                    self.description_open = true;
                } else {
                    self.warning("Load a dataset before saving.");
                }
            }
            if ui.button("Load from Database").clicked() {
                self.tab = Tab::Database;
                if self.refresh_runs() && self.runs.is_empty() {
                    self.warning("No runs found in the database.");
                }
            }
            if ui.button("Plot Data").clicked() {
                self.make_plot();
            }
        });
        let columns = self
            .state
            .dataset()
            .map(|data| data.columns().to_vec())
            .unwrap_or_default();
        ui.horizontal_wrapped(|ui| {
            ui.label("X-axis:");
            egui::ComboBox::from_id_salt("x_axis")
                .selected_text(&self.x_column)
                .show_ui(ui, |ui| {
                    for column in &columns {
                        ui.selectable_value(&mut self.x_column, column.clone(), column);
                    }
                });
            ui.label("Y-axis:");
            egui::ComboBox::from_id_salt("y_axis")
                .selected_text(&self.y_column)
                .show_ui(ui, |ui| {
                    for column in &columns {
                        ui.selectable_value(&mut self.y_column, column.clone(), column);
                    }
                });
        });
    }

    fn plot_tab(&self, ui: &mut egui::Ui) {
        if let Some(chart) = &self.plot {
            ui.heading(format!("{} vs {}", chart.y, chart.x));
            Plot::new("scatter_plot")
                .x_axis_label(&chart.x)
                .y_axis_label(&chart.y)
                .show_grid(true)
                .show(ui, |plot_ui| {
                    plot_ui.points(Points::new(chart.points.clone()));
                });
        } else {
            ui.label("Load data, select columns, and choose Plot Data.");
        }
    }

    fn data_tab(&self, ui: &mut egui::Ui) {
        let Some(data) = self.state.dataset() else {
            ui.label("No dataset loaded.");
            return;
        };
        if data.columns().is_empty() {
            ui.label("The dataset has no columns.");
            return;
        }
        egui::ScrollArea::horizontal().show(ui, |ui| {
            TableBuilder::new(ui)
                .id_salt("dataset_table")
                .striped(true)
                .columns(Column::initial(140.0).resizable(true), data.columns().len())
                .header(24.0, |mut header| {
                    for column in data.columns() {
                        header.col(|ui| {
                            ui.strong(column);
                        });
                    }
                })
                .body(|body| {
                    body.rows(22.0, data.rows().len(), |mut row| {
                        for value in &data.rows()[row.index()] {
                            row.col(|ui| {
                                ui.label(cell_text(value));
                            });
                        }
                    });
                });
        });
    }

    fn database_tab(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            if ui.button("Refresh List").clicked() && self.refresh_runs() {
                self.success("Database runs refreshed.");
            }
            if ui.button("Load Selected").clicked() {
                self.load_selected();
            }
            if ui.button("Delete Selected").clicked() {
                if self.selected_run.is_some() {
                    self.delete_open = true;
                } else {
                    self.warning("Select a run to delete.");
                }
            }
        });
        let selected = &mut self.selected_run;
        egui::ScrollArea::horizontal().show(ui, |ui| {
            TableBuilder::new(ui)
                .id_salt("runs_table")
                .striped(true)
                .column(Column::initial(60.0).resizable(true))
                .columns(Column::initial(180.0).resizable(true), 4)
                .header(24.0, |mut header| {
                    for title in ["ID", "Timestamp", "Description", "File Path", "Shape"] {
                        header.col(|ui| {
                            ui.strong(title);
                        });
                    }
                })
                .body(|body| {
                    body.rows(22.0, self.runs.len(), |mut row| {
                        let run = &self.runs[row.index()];
                        let values = [
                            run.id.to_string(),
                            run.timestamp.clone(),
                            run.description.clone().unwrap_or_default(),
                            run.file_path.clone().unwrap_or_default(),
                            format!("{} x {}", run.shape.0, run.shape.1),
                        ];
                        for value in values {
                            row.col(|ui| {
                                if ui.selectable_label(*selected == Some(run.id), value).clicked() {
                                    *selected = Some(run.id);
                                }
                            });
                        }
                    });
                });
        });
    }

    fn dialogs(&mut self, ctx: &egui::Context) {
        if self.description_open {
            let mut open = true;
            let mut save = false;
            let mut cancel = false;
            egui::Window::new("Save to Database")
                .open(&mut open)
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Enter a description for this run:");
                    ui.text_edit_singleline(&mut self.description);
                    ui.horizontal(|ui| {
                        save = ui.button("Save").clicked();
                        cancel = ui.button("Cancel").clicked();
                    });
                });
            if save && open && !cancel {
                let description = self.description.clone();
                self.description_open = false;
                self.save_description(&description);
            } else if !open || cancel || ctx.input(|input| input.key_pressed(egui::Key::Escape)) {
                self.description_open = false;
            }
        }
        if self.delete_open {
            let mut confirm = false;
            let mut cancel = false;
            let response = egui::containers::modal::Modal::new(egui::Id::new("delete_confirmation"))
                .show(ctx, |ui| {
                    ui.heading("Delete run?");
                    ui.label(format!("Delete run {}?", self.selected_run.unwrap_or_default()));
                    ui.horizontal(|ui| {
                        confirm = ui.button("Delete").clicked();
                        cancel = ui.button("Cancel").clicked();
                    });
                });
            if confirm {
                self.delete_open = false;
                self.delete_selected(true);
            } else if cancel || response.should_close() {
                self.delete_open = false;
            }
        }
    }
}

fn cell_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(text) => text.clone(),
        _ => value.to_string(),
    }
}

impl eframe::App for ThermoVizApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let enabled = !self.description_open && !self.delete_open;
        egui::TopBottomPanel::top("controls").show(ctx, |ui| {
            ui.add_enabled_ui(enabled, |ui| {
                ui.heading(TITLE);
                self.controls(ui);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.tab, Tab::Plot, "Plot");
                    ui.selectable_value(&mut self.tab, Tab::Data, "Data");
                    ui.selectable_value(&mut self.tab, Tab::Database, "Database");
                });
                if let Some(feedback) = &self.feedback {
                    ui.colored_label(feedback.color, &feedback.text);
                }
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.add_enabled_ui(enabled, |ui| match self.tab {
                Tab::Plot => self.plot_tab(ui),
                Tab::Data => self.data_tab(ui),
                Tab::Database => self.database_tab(ui),
            });
        });
        self.dialogs(ctx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Dataset;
    use serde_json::json;
    use tempfile::tempdir;

    #[test]
    fn cancelled_import_and_failed_import_preserve_current_data_and_plot() {
        let temp = tempdir().unwrap();
        let mut app = ThermoVizApp::new(Database::open(temp.path().join("ui.db")).unwrap());
        app.state
            .load_dataset(
                Dataset::new(vec!["x".into(), "y".into()], vec![vec![json!(1), json!(2)]])
                    .unwrap(),
                None,
            )
            .unwrap();
        app.reset_axes();
        app.make_plot();
        app.import_selection(None);
        assert_eq!(app.state.dataset().unwrap().shape(), (1, 2));
        assert_eq!(app.plot.as_ref().unwrap().points, vec![[1.0, 2.0]]);
        app.import_selection(Some(&temp.path().join("missing.xlsx")));
        assert_eq!(app.state.dataset().unwrap().shape(), (1, 2));
        assert_eq!(app.plot.as_ref().unwrap().points, vec![[1.0, 2.0]]);
        assert!(app.feedback.as_ref().unwrap().text.contains("Failed to load Excel"));
    }

    #[test]
    fn save_load_and_delete_update_ui_and_database() {
        let temp = tempdir().unwrap();
        let mut app = ThermoVizApp::new(Database::open(temp.path().join("ui.db")).unwrap());
        let sample = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("sample_data.xlsx");
        app.import_selection(Some(&sample));
        assert!(app.state.dataset().is_some());
        app.save_description("sample");
        let id = app.state.current_run_id().unwrap();
        assert_eq!(app.runs.len(), 1);
        app.selected_run = Some(id);
        app.load_selected();
        assert_eq!(app.state.current_run_id(), Some(id));
        assert_eq!(app.x_column, app.state.dataset().unwrap().columns()[0]);
        app.delete_selected(false);
        assert_eq!(app.runs.len(), 1);
        assert!(app.state.dataset().is_some());
        app.delete_selected(true);
        assert!(app.runs.is_empty());
        assert!(app.state.dataset().is_none());
        assert!(app.plot.is_none());
    }

    #[test]
    fn plot_failure_clears_stale_chart_and_reports_context() {
        let temp = tempdir().unwrap();
        let mut app = ThermoVizApp::new(Database::open(temp.path().join("ui.db")).unwrap());
        app.state
            .load_dataset(
                Dataset::new(vec!["x".into(), "y".into()], vec![vec![json!(1), json!(2)]])
                    .unwrap(),
                None,
            )
            .unwrap();
        app.reset_axes();
        app.make_plot();
        app.y_column = "missing".into();
        app.make_plot();
        assert!(app.plot.is_none());
        assert!(app.feedback.as_ref().unwrap().text.contains("Failed to plot"));
    }

    #[test]
    fn closing_dialogs_does_not_save_or_delete() {
        let temp = tempdir().unwrap();
        let mut app = ThermoVizApp::new(Database::open(temp.path().join("ui.db")).unwrap());
        app.state
            .load_dataset(Dataset::new(vec!["x".into()], vec![vec![json!(1)]]).unwrap(), None)
            .unwrap();
        let ctx = egui::Context::default();
        app.description_open = true;
        app.description = "not saved".into();
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.dialogs(ctx));
        let _ = ctx.run(escape_input(), |ctx| app.dialogs(ctx));
        assert!(!app.description_open);
        assert!(app.state.list_runs().unwrap().is_empty());

        app.save_description("saved");
        app.selected_run = app.state.current_run_id();
        app.delete_open = true;
        let ctx = egui::Context::default();
        let _ = ctx.run(egui::RawInput::default(), |ctx| app.dialogs(ctx));
        let _ = ctx.run(escape_input(), |ctx| app.dialogs(ctx));
        assert!(!app.delete_open);
        assert_eq!(app.state.list_runs().unwrap().len(), 1);
        assert!(app.state.dataset().is_some());
    }

    #[test]
    fn all_tabs_render_headlessly_with_a_loaded_run() {
        let temp = tempdir().unwrap();
        let mut app = ThermoVizApp::new(Database::open(temp.path().join("ui.db")).unwrap());
        app.state
            .load_dataset(
                Dataset::new(vec!["x".into(), "y".into()], vec![vec![json!(1), json!(2)]])
                    .unwrap(),
                None,
            )
            .unwrap();
        app.reset_axes();
        app.make_plot();
        app.save_description("example");
        let ctx = egui::Context::default();
        for tab in [Tab::Plot, Tab::Data, Tab::Database] {
            let _ = ctx.run(egui::RawInput::default(), |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| match tab {
                    Tab::Plot => app.plot_tab(ui),
                    Tab::Data => app.data_tab(ui),
                    Tab::Database => app.database_tab(ui),
                });
            });
        }
    }

    fn escape_input() -> egui::RawInput {
        egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        }
    }
}
