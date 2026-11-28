use std::fs;

use tempfile::tempdir;
use thermoviz::{Database, Dataset};

#[test]
fn reads_and_writes_a_database_created_by_python() {
    let fixture = Database::open("tests/fixtures/python_compat.db").unwrap();
    let runs = fixture.list_runs().unwrap();
    assert_eq!(runs.len(), 1);
    assert_eq!(runs[0].id, 1);
    assert_eq!(runs[0].description.as_deref(), Some("compatibility fixture"));
    assert_eq!(runs[0].shape, (2, 2));

    let loaded = fixture.get_run(1).unwrap().unwrap();
    assert_eq!(loaded.dataset.columns(), &["temperature".to_owned(), "note".to_owned()]);
    assert_eq!(loaded.dataset.rows()[0][0], serde_json::json!(300.0));
    assert!(loaded.dataset.rows()[1][0].is_null());

    let temp = tempdir().unwrap();
    let copy_path = temp.path().join("copy.db");
    fs::copy("tests/fixtures/python_compat.db", &copy_path).unwrap();
    let copy = Database::open(copy_path).unwrap();
    let second = Dataset::new(vec!["value".into()], vec![vec![serde_json::json!(1)] ]).unwrap();
    let id = copy.add_run(&second, "rust append", "").unwrap();
    assert_eq!(id, 2);
    assert_eq!(copy.list_runs().unwrap().len(), 2);
}
