use serde_json::json;
use thermoviz::Dataset;

#[test]
fn split_json_preserves_columns_rows_and_null_cells() {
    let dataset = Dataset::new(
        vec!["temperature".into(), "note".into()],
        vec![vec![json!(300.0), json!(null)], vec![json!(310.0), json!("ok")]],
    )
    .unwrap();

    assert_eq!(dataset.shape(), (2, 2));
    assert_eq!(
        dataset.to_split_json(),
        json!({
            "columns": ["temperature", "note"],
            "index": [0, 1],
            "data": [[300.0, null], [310.0, "ok"]]
        })
    );
}

#[test]
fn empty_dataset_retains_its_columns_and_shape() {
    let dataset = Dataset::new(vec!["temperature".into()], vec![]).unwrap();

    assert_eq!(dataset.shape(), (0, 1));
    assert_eq!(
        Dataset::from_split_json(&dataset.to_split_json()).unwrap(),
        dataset
    );
}
