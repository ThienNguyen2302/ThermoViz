use rusqlite::Connection;
use serde_json::json;
use tempfile::tempdir;
use thermoviz::{Database, Dataset};

fn sample_dataset() -> Dataset {
    Dataset::new(
        vec!["temperature".into(), "pressure".into()],
        vec![vec![json!(300.0), json!(101325.0)], vec![json!(310.0), json!(110000.0)]],
    )
    .unwrap()
}

#[test]
fn initialization_creates_expected_tables_and_indexes() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("thermoviz.db");
    Database::open(&path).unwrap();
    Database::open(&path).unwrap();

    let connection = Connection::open(path).unwrap();
    let tables: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let indexes: Vec<String> = connection
        .prepare("SELECT name FROM sqlite_master WHERE type = 'index'")
        .unwrap()
        .query_map([], |row| row.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();

    for table in ["runs", "network_components", "network_relationships", "measurements", "app_state"] {
        assert!(tables.iter().any(|name| name == table), "missing {table}");
    }
    for index in ["idx_measurements_run_component", "idx_measurements_type_time", "idx_components_type"] {
        assert!(indexes.iter().any(|name| name == index), "missing {index}");
    }
}

#[test]
fn run_round_trip_keeps_dataset_and_metadata() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("test.db")).unwrap();
    let dataset = sample_dataset();

    let id = db.add_run(&dataset, "baseline run", "sample_data.xlsx").unwrap();
    let loaded = db.get_run(id).unwrap().unwrap();

    assert_eq!(loaded.dataset, dataset);
    assert_eq!(loaded.description.as_deref(), Some("baseline run"));
    assert_eq!(loaded.file_path.as_deref(), Some("sample_data.xlsx"));
}

#[test]
fn empty_dataset_round_trips_with_columns_and_shape() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("test.db")).unwrap();
    let dataset = Dataset::new(vec!["temperature".into(), "pressure".into()], vec![]).unwrap();

    let id = db.add_run(&dataset, "", "").unwrap();
    let loaded = db.get_run(id).unwrap().unwrap();

    assert_eq!(loaded.dataset, dataset);
    assert_eq!(loaded.dataset.shape(), (0, 2));
}

#[test]
fn runs_are_listed_newest_first_and_delete_is_idempotent() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("test.db")).unwrap();
    let first = db.add_run(&sample_dataset(), "first", "").unwrap();
    let second = db.add_run(&sample_dataset(), "second", "").unwrap();

    let runs = db.list_runs().unwrap();
    assert_eq!(runs.iter().map(|run| run.id).collect::<Vec<_>>(), vec![second, first]);
    assert!(db.delete_run(first).unwrap());
    assert!(!db.delete_run(first).unwrap());
    assert!(db.get_run(first).unwrap().is_none());
}

#[test]
fn malformed_run_json_returns_an_error() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("test.db");
    let db = Database::open(&path).unwrap();
    let id = db.add_run(&sample_dataset(), "bad", "").unwrap();
    let connection = Connection::open(path).unwrap();
    connection.execute("UPDATE runs SET data_json = ?1 WHERE id = ?2", ("not json", id)).unwrap();

    assert!(db.get_run(id).is_err());
}
