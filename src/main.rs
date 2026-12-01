use thermoviz::{Database, ThermoVizApp};

fn main() -> eframe::Result<()> {
    let database = Database::open_default().map_err(|error| {
        eframe::Error::AppCreation(format!("could not open database: {error}").into())
    })?;

    let options = eframe::NativeOptions {
        viewport: eframe::egui::ViewportBuilder::default()
            .with_inner_size([1100.0, 700.0])
            .with_title("Ideal Gas Law Explorer"),
        ..Default::default()
    };

    eframe::run_native(
        "Ideal Gas Law Explorer",
        options,
        Box::new(|_cc| Ok(Box::new(ThermoVizApp::new(database)))),
    )
}
