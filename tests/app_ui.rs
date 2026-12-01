use tempfile::tempdir;
use thermoviz::{Database, RunSummary, ThermoVizApp, run_display_order};

#[test]
fn constructs_desktop_app_without_opening_a_window() {
    let temp = tempdir().unwrap();
    let database = Database::open(temp.path().join("ui.db")).unwrap();
    let app = ThermoVizApp::new(database);
    assert_eq!(app.title(), "Ideal Gas Law Explorer");
}

#[test]
fn database_runs_keep_newest_first_for_display() {
    let runs = vec![
        RunSummary {
            id: 2,
            timestamp: "2026-12-01T20:00:00Z".to_owned(),
            description: Some("newer".to_owned()),
            file_path: None,
            shape: (1, 1),
        },
        RunSummary {
            id: 1,
            timestamp: "2026-12-01T19:00:00Z".to_owned(),
            description: Some("older".to_owned()),
            file_path: None,
            shape: (1, 1),
        },
    ];

    assert_eq!(
        run_display_order(&runs)
            .iter()
            .map(|run| run.id)
            .collect::<Vec<_>>(),
        vec![2, 1]
    );
}
