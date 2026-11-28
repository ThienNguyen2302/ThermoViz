use thermoviz::read_excel;

#[test]
fn imports_xlsx_sample_workbook() {
    let dataset = read_excel("sample_data.xlsx").unwrap();
    assert_eq!(dataset.shape(), (100, 4));
    assert_eq!(dataset.columns(), &["Temperature (K)".to_owned(), "Volume (m3)".to_owned(), "Pressure (Pa)".to_owned(), "n (mol)".to_owned()]);
    assert_eq!(dataset.rows()[0][0].as_f64(), Some(200.0));
}

#[test]
fn imports_legacy_xls_fixture() {
    let dataset = read_excel("tests/fixtures/tiny.xls").unwrap();
    assert_eq!(dataset.columns(), &["temperature".to_owned()]);
    assert_eq!(dataset.shape(), (1, 1));
    assert_eq!(dataset.rows()[0][0].as_f64(), Some(300.0));
}

#[test]
fn invalid_workbook_returns_an_error() {
    let error = read_excel("tests/fixtures/does-not-exist.xlsx").unwrap_err();
    assert!(error.to_string().contains("workbook") || error.to_string().contains("file"));
}
