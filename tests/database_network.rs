use rusqlite::Connection;
use serde_json::json;
use tempfile::tempdir;
use thermoviz::{Database, Dataset};

fn run(db: &Database) -> i64 {
    db.add_run(&Dataset::new(vec!["value".into()], vec![vec![json!(1)]]).unwrap(), "", "").unwrap()
}

#[test]
fn components_support_json_crud_and_type_filtering() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("db.sqlite")).unwrap();
    let run_id = run(&db);
    let id = db.add_component("Tank 1", "tank", Some(json!({"volume": 10.0})), Some(run_id)).unwrap();

    assert_eq!(db.get_component(id).unwrap().unwrap().properties, Some(json!({"volume": 10.0})));
    assert_eq!(db.get_components_by_type("tank").unwrap()[0].id, id);
    assert!(db.update_component(id, Some("Tank A"), None, Some(json!({"volume": 12.5})) ).unwrap());
    assert_eq!(db.get_component(id).unwrap().unwrap().name, "Tank A");
}

#[test]
fn relationships_reject_self_loops_and_support_analysis() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("db.sqlite")).unwrap();
    let source = db.add_component("Tank", "tank", None, None).unwrap();
    let target = db.add_component("Valve", "valve", None, None).unwrap();
    let relationship = db.add_relationship(source, target, "fluid_flow", Some(json!({"diameter": 0.1})), None).unwrap();

    assert_eq!(db.get_relationship(relationship).unwrap().unwrap().properties, Some(json!({"diameter": 0.1})));
    assert_eq!(db.get_neighbors(source).unwrap(), vec![(target, "fluid_flow".to_owned(), Some(json!({"diameter": 0.1})))]);
    assert_eq!(db.get_component_degree(source).unwrap(), 1);
    assert!(db.add_relationship(source, source, "invalid", None, None).is_err());
}

#[test]
fn measurements_filter_and_order_by_run_and_component() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("db.sqlite")).unwrap();
    let run_id = run(&db);
    let component = db.add_component("Sensor", "sensor", None, None).unwrap();
    let first = db.add_measurement(Some(component), run_id, Some(2.0), "temperature", 301.0, Some("K")).unwrap();
    let second = db.add_measurement(Some(component), run_id, Some(1.0), "temperature", 300.0, Some("K")).unwrap();
    db.add_measurement(None, run_id, Some(3.0), "pressure", 101325.0, Some("Pa")).unwrap();

    let by_run = db.get_measurements_for_run(run_id, None, None).unwrap();
    assert_eq!(by_run.iter().map(|m| m.id).collect::<Vec<_>>(), vec![second, first, by_run[2].id]);
    assert_eq!(db.get_measurements_for_run(run_id, Some(component), Some("temperature")).unwrap().len(), 2);
    assert_eq!(db.get_measurements_for_component(component, Some(run_id), None).unwrap().len(), 2);
}

#[test]
fn app_state_replaces_existing_json_value() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("db.sqlite")).unwrap();
    db.save_app_state("plot", &json!({"x": "temperature", "y": "pressure"})).unwrap();
    db.save_app_state("plot", &json!({"x": "volume", "y": "pressure"})).unwrap();
    assert_eq!(db.load_app_state("plot").unwrap(), Some(json!({"x": "volume", "y": "pressure"})));
    assert_eq!(db.load_app_state("missing").unwrap(), None);
}

#[test]
fn foreign_keys_and_run_delete_lifecycle_are_enforced() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("db.sqlite")).unwrap();
    assert!(db.add_relationship(999, 1000, "fluid_flow", None, None).is_err());
    assert!(db.add_measurement(None, 999, Some(0.0), "pressure", 1.0, None).is_err());

    let run_id = run(&db);
    let component = db.add_component("Tank", "tank", None, Some(run_id)).unwrap();
    let other = db.add_component("Valve", "valve", None, None).unwrap();
    let relationship = db.add_relationship(component, other, "fluid_flow", None, Some(run_id)).unwrap();
    db.add_measurement(Some(component), run_id, Some(0.0), "pressure", 1.0, None).unwrap();
    assert!(db.delete_run(run_id).unwrap());
    assert!(db.get_measurements_for_component(component, None, None).unwrap().is_empty());
    assert_eq!(db.get_component(component).unwrap().unwrap().created_in_run, None);
    assert_eq!(db.get_relationship(relationship).unwrap().unwrap().created_in_run, None);
}

#[test]
fn component_delete_removes_relationships_and_nulls_measurement_component() {
    let temp = tempdir().unwrap();
    let db = Database::open(temp.path().join("db.sqlite")).unwrap();
    let run_id = run(&db);
    let component = db.add_component("Sensor", "sensor", None, None).unwrap();
    let other = db.add_component("Tank", "tank", None, None).unwrap();
    let relationship = db.add_relationship(component, other, "signal", None, None).unwrap();
    let measurement = db.add_measurement(Some(component), run_id, Some(0.0), "temperature", 300.0, None).unwrap();

    assert!(db.delete_component(component).unwrap());
    assert!(db.get_relationship(relationship).unwrap().is_none());
    let rows = db.get_measurements_for_run(run_id, None, None).unwrap();
    assert_eq!(rows[0].id, measurement);
    assert_eq!(rows[0].component_id, None);
}

#[test]
fn legacy_relationship_schema_is_migrated() {
    let temp = tempdir().unwrap();
    let path = temp.path().join("legacy.sqlite");
    let connection = Connection::open(&path).unwrap();
    connection.execute_batch("\
        CREATE TABLE runs (id INTEGER PRIMARY KEY AUTOINCREMENT, timestamp TEXT NOT NULL, description TEXT, file_path TEXT, data_json TEXT, columns_json TEXT, shape_json TEXT);\
        CREATE TABLE network_components (id INTEGER PRIMARY KEY AUTOINCREMENT, name TEXT NOT NULL, component_type TEXT NOT NULL, properties TEXT, created_in_run INTEGER, FOREIGN KEY (created_in_run) REFERENCES runs(id) ON DELETE SET NULL);\
        CREATE TABLE network_relationships (id INTEGER PRIMARY KEY AUTOINCREMENT, source_component_id INTEGER NOT NULL, target_component_id INTEGER NOT NULL, relationship_type TEXT NOT NULL, properties TEXT, created_in_run INTEGER, FOREIGN KEY (source_component_id) REFERENCES network_components(id), FOREIGN KEY (target_component_id) REFERENCES network_components(id), FOREIGN KEY (created_in_run) REFERENCES runs(id), CHECK (source_component_id != target_component_id));\
        CREATE TABLE measurements (id INTEGER PRIMARY KEY AUTOINCREMENT, component_id INTEGER, run_id INTEGER NOT NULL, timestamp REAL, measurement_type TEXT NOT NULL, value REAL NOT NULL, unit TEXT, FOREIGN KEY (component_id) REFERENCES network_components(id) ON DELETE SET NULL, FOREIGN KEY (run_id) REFERENCES runs(id) ON DELETE CASCADE);\
        CREATE TABLE app_state (id INTEGER PRIMARY KEY, key TEXT UNIQUE NOT NULL, value TEXT, updated_at TEXT NOT NULL);").unwrap();
    drop(connection);

    let db = Database::open(&path).unwrap();
    let run_id = run(&db);
    let source = db.add_component("Tank", "tank", None, Some(run_id)).unwrap();
    let target = db.add_component("Valve", "valve", None, None).unwrap();
    let relationship = db.add_relationship(source, target, "fluid_flow", None, Some(run_id)).unwrap();
    assert!(db.delete_run(run_id).unwrap());
    assert_eq!(db.get_relationship(relationship).unwrap().unwrap().created_in_run, None);
}
