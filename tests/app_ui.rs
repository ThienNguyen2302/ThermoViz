use tempfile::tempdir;
use thermoviz::{Database, ThermoVizApp};

#[test]
fn constructs_desktop_app_without_opening_a_window() {
    let temp = tempdir().unwrap();
    let database = Database::open(temp.path().join("ui.db")).unwrap();
    let app = ThermoVizApp::new(database);
    assert_eq!(app.title(), "Ideal Gas Law Explorer");
}
