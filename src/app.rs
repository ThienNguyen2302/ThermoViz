use eframe::egui;
use egui_extras::{Column, TableBuilder};
use egui_plot::{Legend, Plot, PlotPoints, Points};

use crate::{AppState, Database, RunSummary};

pub fn run_display_order(runs: &[RunSummary]) -> &[RunSummary] {
    runs
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Tab {
    Plot,
    Data,
    Database,
}

pub struct ThermoVizApp {
    state: AppState,
    tab: Tab,
    x_column: String,
    y_column: String,
    save_description: String,
    show_save_dialog: bool,
    delete_id: Option<i64>,
    feedback: Option<(bool, String)>,
}

impl ThermoVizApp {
    pub fn new(database: Database) -> Self {
        Self {
            state: AppState::new(database),
            tab: Tab::Plot,
            x_column: String::new(),
            y_column: String::new(),
            save_description: String::new(),
            show_save_dialog: false,
            delete_id: None,
            feedback: None,
        }
    }

    pub fn title(&self) -> &'static str {
        "Ideal Gas Law Explorer"
    }

    fn sync_plot_columns(&mut self) {
        let Some(dataset) = self.state.dataset() else {
            self.x_column.clear();
            self.y_column.clear();
            return;
        };
        let columns = dataset.columns();
        if !columns.iter().any(|column| column == &self.x_column) {
            self.x_column = columns.first().cloned().unwrap_or_default();
        }
        if !columns.iter().any(|column| column == &self.y_column) {
            self.y_column = columns
                .get(1)
                .cloned()
                .or_else(|| columns.first().cloned())
                .unwrap_or_default();
        }
    }

    fn open_workbook(&mut self) {
        let path = rfd::FileDialog::new()
            .add_filter("Excel workbooks", &["xlsx", "xls"])
            .set_title("Open Excel Workbook")
            .pick_file();
        match path {
            None => {}
            Some(path) => match self.state.load_dataset_selection(Some(&path)) {
                Ok(true) => {
                    self.sync_plot_columns();
                    self.feedback = Some((true, format!("Opened {}", path.display())));
                }
                Ok(false) => {}
                Err(error) => self.feedback = Some((false, format!("Open failed: {error}"))),
            },
        }
    }

    fn save_current(&mut self) {
        match self.state.save_current(Some(&self.save_description)) {
            Ok(Some(id)) => self.feedback = Some((true, format!("Saved run #{id}"))),
            Ok(None) => {}
            Err(error) => self.feedback = Some((false, format!("Save failed: {error}"))),
        }
        self.show_save_dialog = false;
        self.save_description.clear();
    }

    fn render_plot(&mut self, ui: &mut egui::Ui) {
        ui.heading("Plot");
        let Some(dataset) = self.state.dataset() else {
            ui.label("Open an Excel workbook to begin.");
            return;
        };

        let columns = dataset.columns().to_vec();
        ui.horizontal(|ui| {
            egui::ComboBox::from_label("X")
                .selected_text(&self.x_column)
                .show_ui(ui, |ui| {
                    for column in &columns {
                        ui.selectable_value(&mut self.x_column, column.clone(), column);
                    }
                });
            egui::ComboBox::from_label("Y")
                .selected_text(&self.y_column)
                .show_ui(ui, |ui| {
                    for column in &columns {
                        ui.selectable_value(&mut self.y_column, column.clone(), column);
                    }
                });
        });

        match self.state.plot_points(&self.x_column, &self.y_column) {
            Ok(points) => {
                let plot_points = PlotPoints::from(points);
                Plot::new("thermoviz_scatter")
                    .legend(Legend::default())
                    .x_axis_label(&self.x_column)
                    .y_axis_label(&self.y_column)
                    .show_grid(true)
                    .show(ui, |plot_ui| {
                        plot_ui.points(Points::new(plot_points).name("Data").radius(3.0_f32));
                    });
            }
            Err(error) => self.feedback = Some((false, format!("Plot failed: {error}"))),
        }
    }

    fn render_data(&mut self, ui: &mut egui::Ui) {
        ui.heading("Data");
        let Some(dataset) = self.state.dataset() else {
            ui.label("Open an Excel workbook to view tabular data.");
            return;
        };

        let row_count = dataset.rows().len();
        let table = TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .vscroll(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .columns(Column::auto(), dataset.columns().len());
        table
            .header(20.0, |mut header| {
                for column in dataset.columns() {
                    header.col(|ui| {
                        ui.strong(column);
                    });
                }
            })
            .body(|body| {
                body.rows(20.0, row_count, |mut row| {
                    let row_index = row.index();
                    for value in &dataset.rows()[row_index] {
                        row.col(|ui| {
                            ui.label(
                                value
                                    .as_str()
                                    .map(str::to_owned)
                                    .unwrap_or_else(|| value.to_string()),
                            );
                        });
                    }
                });
            });
    }

    fn render_database(&mut self, ui: &mut egui::Ui) {
        ui.heading("Database");
        ui.horizontal(|ui| {
            if ui.button("Refresh").clicked() {
                match self.state.list_runs() {
                    Ok(_) => self.feedback = Some((true, "Run list refreshed".to_owned())),
                    Err(error) => self.feedback = Some((false, format!("Refresh failed: {error}"))),
                }
            }
        });

        let runs = match self.state.list_runs() {
            Ok(runs) => runs,
            Err(error) => {
                ui.colored_label(egui::Color32::RED, format!("Could not load runs: {error}"));
                return;
            }
        };

        let table = TableBuilder::new(ui)
            .striped(true)
            .resizable(true)
            .vscroll(true)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(Column::auto())
            .column(Column::auto())
            .column(Column::remainder())
            .column(Column::remainder())
            .column(Column::auto());
        table
            .header(20.0, |mut header| {
                for name in ["ID", "Timestamp", "Description", "File", "Shape"] {
                    header.col(|ui| {
                        ui.strong(name);
                    });
                }
            })
            .body(|mut body| {
                for run in run_display_order(&runs) {
                    body.row(22.0, |mut row| {
                        row.col(|ui| {
                            ui.label(run.id.to_string());
                        });
                        row.col(|ui| {
                            ui.label(&run.timestamp);
                        });
                        row.col(|ui| {
                            ui.label(run.description.as_deref().unwrap_or(""));
                        });
                        row.col(|ui| {
                            ui.label(run.file_path.as_deref().unwrap_or(""));
                        });
                        row.col(|ui| {
                            ui.horizontal(|ui| {
                                if ui.button("Load").clicked() {
                                    let result = self.state.load_run(run.id);
                                    match result {
                                        Ok(()) => {
                                            self.sync_plot_columns();
                                            self.feedback =
                                                Some((true, format!("Loaded run #{}", run.id)));
                                        }
                                        Err(error) => {
                                            self.feedback =
                                                Some((false, format!("Load failed: {error}")))
                                        }
                                    }
                                }
                                if ui.button("Delete").clicked() {
                                    self.delete_id = Some(run.id);
                                }
                            });
                            ui.label(format!("{} x {}", run.shape.0, run.shape.1));
                        });
                    });
                }
            });
    }
}

impl eframe::App for ThermoVizApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading(self.title());
            ui.horizontal(|ui| {
                if ui.button("Open Workbook").clicked() {
                    self.open_workbook();
                }
                if ui.button("Save Run").clicked() {
                    self.show_save_dialog = self.state.dataset().is_some();
                    if self.state.dataset().is_none() {
                        self.feedback =
                            Some((false, "Save failed: no dataset is loaded".to_owned()));
                    }
                }
            });

            ui.separator();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.tab, Tab::Plot, "Plot");
                ui.selectable_value(&mut self.tab, Tab::Data, "Data");
                ui.selectable_value(&mut self.tab, Tab::Database, "Database");
            });
            ui.separator();

            match self.tab {
                Tab::Plot => self.render_plot(ui),
                Tab::Data => self.render_data(ui),
                Tab::Database => self.render_database(ui),
            }

            if let Some((success, message)) = &self.feedback {
                ui.separator();
                if *success {
                    ui.colored_label(egui::Color32::GREEN, message);
                } else {
                    ui.colored_label(egui::Color32::RED, message);
                }
            }
        });

        if self.show_save_dialog {
            egui::Window::new("Save Run")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label("Description");
                    ui.text_edit_singleline(&mut self.save_description);
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.show_save_dialog = false;
                        }
                        if ui.button("Save").clicked() {
                            self.save_current();
                        }
                    });
                });
        }

        if let Some(id) = self.delete_id {
            egui::Window::new("Delete Run")
                .collapsible(false)
                .resizable(false)
                .show(ctx, |ui| {
                    ui.label(format!("Delete run #{id}?"));
                    ui.horizontal(|ui| {
                        if ui.button("Cancel").clicked() {
                            self.delete_id = None;
                        }
                        if ui.button("Delete").clicked() {
                            match self.state.delete_run(id, true) {
                                Ok(Some(true)) => {
                                    self.feedback = Some((true, format!("Deleted run #{id}")))
                                }
                                Ok(Some(false)) => {
                                    self.feedback = Some((false, format!("Run #{id} not found")))
                                }
                                Ok(None) => {}
                                Err(error) => {
                                    self.feedback = Some((false, format!("Delete failed: {error}")))
                                }
                            }
                            self.delete_id = None;
                        }
                    });
                });
        }
    }
}
