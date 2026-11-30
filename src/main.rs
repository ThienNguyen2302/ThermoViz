use eframe::egui;
use thermoviz::{Database, ThermoVizApp};

fn main() {
    let database = match Database::open_default() {
        Ok(database) => database,
        Err(error) => {
            let message = format!("Failed to open the local database: {error}");
            eprintln!("{message}");
            rfd::MessageDialog::new()
                .set_title("Ideal Gas Law Explorer")
                .set_description(&message)
                .set_level(rfd::MessageLevel::Error)
                .show();
            return;
        }
    };
    let app = ThermoVizApp::new(database);
    let title = app.title();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    if let Err(error) = eframe::run_native(title, options, Box::new(|_| Ok(Box::new(app)))) {
        let message = format!("Failed to start the desktop application: {error}");
        eprintln!("{message}");
        rfd::MessageDialog::new()
            .set_title(title)
            .set_description(&message)
            .set_level(rfd::MessageLevel::Error)
            .show();
    }
}
