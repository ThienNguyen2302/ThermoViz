use std::path::Path;

use serde_json::json;
use tempfile::tempdir;
use thermoviz::{AppError, AppState, Database, Dataset};

fn app() -> AppState {
    let temp = Box::leak(Box::new(tempdir().unwrap()));
    let path = temp.path().join("state.db");
    let database = Database::open(path).unwrap();
    let mut app = AppState::new(database);
    app.load_dataset(
        Dataset::new(
            vec!["x".into(), "y".into()],
            vec![vec![json!(1.0), json!(2.0)], vec![json!(3.0), json!(4.0)]],
        )
        .unwrap(),
        Some(Path::new("sample_data.xlsx")),
    )
    .unwrap();
    app
}

#[test]
fn cancelled_actions_leave_state_unchanged() {
    let mut app = app();
    let before = app.dataset().cloned();
    assert_eq!(app.load_dataset_selection(None).unwrap(), false);
    assert_eq!(app.save_current(None).unwrap(), None);
    assert_eq!(app.delete_run(1, false).unwrap(), None);
    assert_eq!(app.dataset(), before.as_ref());
    assert_eq!(app.current_run_id(), None);
}

#[test]
fn plot_points_convert_numeric_columns() {
    let app = app();
    assert_eq!(
        app.plot_points("x", "y").unwrap(),
        vec![[1.0, 2.0], [3.0, 4.0]]
    );
}

#[test]
fn plot_points_reject_missing_or_non_numeric_columns() {
    let mut app = app();
    assert!(matches!(
        app.plot_points("missing", "y"),
        Err(AppError::MissingColumn(_))
    ));
    app.load_dataset(
        Dataset::new(
            vec!["x".into(), "y".into()],
            vec![vec![json!(1.0), json!("bad")]],
        )
        .unwrap(),
        None,
    )
    .unwrap();
    assert!(matches!(
        app.plot_points("x", "y"),
        Err(AppError::NonNumericValue(_))
    ));
}

#[test]
fn save_load_and_delete_run_updates_active_state() {
    let mut app = app();
    let id = app.save_current(Some("baseline")).unwrap().unwrap();
    assert_eq!(app.current_run_id(), Some(id));
    app.load_run(id).unwrap();
    assert_eq!(app.dataset().unwrap().shape(), (2, 2));
    assert_eq!(app.delete_run(id, true).unwrap(), Some(true));
    assert_eq!(app.dataset(), None);
    assert_eq!(app.current_run_id(), None);
}

#[test]
fn sample_workbook_save_load_plot_and_delete_workflow() {
    let temp = tempdir().unwrap();
    let database = Database::open(temp.path().join("workflow.db")).unwrap();
    let mut app = AppState::new(database);

    assert!(
        app.load_dataset_selection(Some(Path::new("sample_data.xlsx")))
            .unwrap()
    );
    assert_eq!(app.dataset().unwrap().shape(), (100, 4));
    assert_eq!(
        app.plot_points("Temperature (K)", "Pressure (Pa)")
            .unwrap()
            .len(),
        100
    );

    let id = app
        .save_current(Some("sample workbook workflow"))
        .unwrap()
        .unwrap();
    app.load_run(id).unwrap();
    assert_eq!(app.current_run_id(), Some(id));
    assert_eq!(app.dataset().unwrap().shape(), (100, 4));

    assert_eq!(app.delete_run(id, true).unwrap(), Some(true));
    assert_eq!(app.dataset(), None);
    assert_eq!(app.current_run_id(), None);
}
