# ThermoViz Rust Desktop Workflow Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add the Rust-native desktop interface and Excel/plot workflows on top of the persistence core while preserving the current user-visible behavior.

**Architecture:** Keep window state and user actions in an `AppState` that can be tested without opening a native window. Use `calamine` to construct the shared `Dataset`, `eframe`/`egui` for the three tabs, `egui_extras` for the data grid, `egui_plot` for scatter plots, and `rfd` for native file selection.

**Tech Stack:** Rust, Cargo, `eframe`, `egui_extras`, `egui_plot`, `rfd`, `calamine`, `serde_json`, and the persistence core from the preceding plan.

**Spec:** [2026-11-28-rust-migration-design.md](../specs/2026-11-28-rust-migration-design.md)

**Prerequisite:** Complete [the Rust persistence core plan](2026-11-28-rust-persistence-core.md).

## Global Constraints

- The final application is one native Rust desktop application with no Python runtime, web server, or Python bridge.
- Keep the application in one Rust crate with focused modules for UI, tabular data/import, plotting, and persistence.
- Preserve the current three-tab workflow, local-first behavior, and existing SQLite contract.
- Support `.xlsx` and `.xls` imports and the `sample_data.xlsx` validation flow.
- Cancelled dialogs do not mutate application or database state; failures are reported with operation context.
- Do not remove the Python implementation until Rust parity and compatibility checks pass.
- Do not overwrite or repurpose the existing untracked migration artifacts.

## Review Focus

- Empty or malformed workbooks: `tests/excel_import.rs` checks explicit errors without panics.
- Blank cells and trailing empty rows: `tests/excel_import.rs` compares the imported shape and null values against the established workbook behavior.
- Non-numeric or missing X/Y selections: `tests/app_state.rs` verifies plotting reports an error and does not corrupt current data.
- File/save/delete dialog cancellation: action tests verify cancellation leaves dataset, active run ID, and database unchanged.
- Reloading a saved run and deleting the active run: `tests/app_state.rs` verifies columns, rows, plot selection reset, and cleared active state.

---

### Task 1: Importing `.xlsx` and `.xls` into the shared table model

**Files:**
- Modify: `Cargo.toml`
- Create: `src/import.rs`
- Modify: `src/lib.rs`
- Test: `tests/excel_import.rs`
- Create: `tests/fixtures/tiny.xls`

**Interfaces:**
- Consumes: `Dataset` and `DatasetError` from the persistence-core plan.
- Produces: `read_excel(path: impl AsRef<Path>) -> Result<Dataset, ImportError>`.

- [ ] **Step 1: Add the Excel reader dependency and create the XLS fixture**

Add `calamine` to `Cargo.toml`. Create a one-sheet `.xls` fixture with a header `temperature` and one numeric value using a temporary fixture-generation command; do not retain a Python application or generator in the final tree.

```powershell
New-Item -ItemType Directory -Force tests\fixtures | Out-Null
uv run --with xlwt python -c "import xlwt; w=xlwt.Workbook(); s=w.add_sheet('Sheet1'); s.write(0,0,'temperature'); s.write(1,0,300.0); w.save('tests/fixtures/tiny.xls')"
```

- [ ] **Step 2: Write failing import tests**

Test that `sample_data.xlsx` yields its expected headers, row count, and numeric values; `tiny.xls` yields a one-column, one-row dataset; blank cells become JSON nulls; and an invalid file or workbook without a worksheet returns an error.

```rust
#[test]
fn imports_legacy_xls_fixture() {
    let dataset = read_excel("tests/fixtures/tiny.xls").unwrap();
    assert_eq!(dataset.columns(), &["temperature".to_owned()]);
    assert_eq!(dataset.shape(), (1, 1));
    assert_eq!(dataset.rows()[0][0], serde_json::json!(300.0));
}
```

- [ ] **Step 3: Run the focused tests and confirm they fail**

Run: `cargo test --test excel_import`
Expected: FAIL because `read_excel` does not exist.

- [ ] **Step 4: Implement workbook parsing**

Use `calamine::open_workbook_auto`, read the first worksheet, treat its first row as column headers, convert empty cells to `Value::Null`, preserve text/boolean/numeric cells, and return a typed error for a missing sheet, malformed workbook, or unsupported cell value. Reject rows whose width does not match the header. Keep the returned path out of `Dataset`; the app action owns source-path metadata.

Run: `cargo test --test excel_import`
Expected: PASS for `.xlsx`, `.xls`, blank cells, and invalid input.

- [ ] **Step 5: Commit Excel import**

```powershell
git add Cargo.toml Cargo.lock src\import.rs src\lib.rs tests\excel_import.rs tests\fixtures\tiny.xls
git commit -m "feat: import Excel workbooks in Rust"
```

### Task 2: Building a testable desktop application state

**Files:**
- Create: `src/app_state.rs`
- Modify: `src/lib.rs`
- Test: `tests/app_state.rs`

**Interfaces:**
- Consumes: `Dataset`, `read_excel`, and `Database`.
- Produces:
  - `AppState::new(database: Database) -> AppState`
  - `AppState::load_dataset_selection(path: Option<&Path>) -> Result<bool, AppError>` (`false` means cancelled)
  - `AppState::plot_points(x_column: &str, y_column: &str) -> Result<Vec<[f64; 2]>, AppError>`
  - `AppState::save_current(description: Option<&str>) -> Result<Option<i64>, AppError>` (`None` means cancelled)
  - `AppState::load_run(id: i64) -> Result<(), AppError>`
  - `AppState::delete_run(id: i64, confirmed: bool) -> Result<Option<bool>, AppError>` (`None` means cancelled)

- [ ] **Step 1: Write failing state-transition tests**

Use a temporary database to test loading a dataset and remembering its source path, saving it, loading the run back, and deleting the active run. Test that cancelled open/save/delete actions leave the dataset, active run ID, and database unchanged. Test that a missing data set, missing column selection, or non-numeric plot value returns a contextual error rather than panicking.

- [ ] **Step 2: Run the state tests and confirm they fail**

Run: `cargo test --test app_state`
Expected: FAIL because `AppState` does not exist.

- [ ] **Step 3: Implement `AppState` actions**

Keep all file/database operations out of widget rendering. Store the active dataset, source path, active run ID, selected X/Y column names, current run summaries, and an optional plot error. `load_dataset_selection(None)`, `save_current(None)`, and `delete_run(id, false)` return their documented cancellation values without mutation. Loading a new workbook updates the source path and clears any old active run ID. Loading a saved run restores the dataset and active ID. Deleting the active run clears the active dataset and selections.

- [ ] **Step 4: Implement plot point conversion and edge-case tests**

Convert finite numeric pairs into plot points and return an error if either selected column is absent or contains a non-numeric value. Do not silently turn an invalid selection into an empty successful plot.

Run: `cargo test --test app_state`
Expected: PASS for save/load/delete state transitions and plotting errors.

- [ ] **Step 5: Commit testable application state**

```powershell
git add src\app_state.rs src\lib.rs tests\app_state.rs
git commit -m "feat: add ThermoViz Rust app state"
```

### Task 3: Implementing the three-tab native UI

**Files:**
- Modify: `Cargo.toml`
- Create: `src/app.rs`
- Create: `src/main.rs`
- Modify: `src/lib.rs`
- Test: `tests/app_ui.rs`

**Interfaces:**
- Consumes: `AppState` from Task 2.
- Produces: A native `eframe` application titled `Ideal Gas Law Explorer` with Plot, Data, and Database tabs and the current user actions.

- [ ] **Step 1: Add desktop dependencies and an app construction test**

Add `eframe`, `egui_extras`, `egui_plot`, and `rfd`. In `tests/app_ui.rs`, add a test that constructs the application state with a temporary database and creates the UI wrapper without opening a native window.

- [ ] **Step 2: Implement the native entry point and three tabs**

Use `eframe::run_native` in `src/main.rs`. In `src/app.rs`, render the application title and tabs; use `egui_extras::TableBuilder` for a scrollable table and `egui_plot::Plot` for the chart. Keep Plot/Data/Database actions calling `AppState` methods rather than issuing SQL in UI code.

- [ ] **Step 3: Implement native open/save selection and cancellation behavior**

Use `rfd::FileDialog` with `.xlsx` and `.xls` filters for workbook selection. If selection returns `None`, leave the current state untouched. Use an `egui::Window` for the run description and an `egui` confirmation modal before deleting a run; closing either modal performs no write.

- [ ] **Step 4: Implement chart and run-list presentation**

Render X/Y selectors from dataset columns and draw selected scatter points with axis labels, title, and grid. Render database rows newest-first with ID, timestamp, description, file path, and shape; wire refresh, load-selected, and delete-selected actions. Show operation-specific errors and success/warning feedback in the window.

- [ ] **Step 5: Format and validate the native app**

Run: `cargo fmt --check`
Expected: PASS.

Run: `cargo test`
Expected: PASS without requiring a display server.

Run: `cargo check`
Expected: PASS for the native executable target.

- [ ] **Step 6: Commit the native UI**

```powershell
git add Cargo.toml Cargo.lock src\app.rs src\main.rs src\lib.rs tests\app_ui.rs
git commit -m "feat: add Rust desktop interface"
```

### Task 4: Verifying the complete desktop workflow

**Files:**
- Modify: `tests/app_state.rs`
- Use: `sample_data.xlsx`

**Interfaces:**
- Consumes: The complete Rust desktop application and persistence core.
- Produces: A documented manual acceptance result for the existing end-to-end user workflow.

- [ ] **Step 1: Run the application with the sample workbook available**

Run: `cargo run`
Expected: A native `Ideal Gas Law Explorer` window opens with all three tabs.

- [ ] **Step 2: Validate workbook import, table display, and plotting**

Open `sample_data.xlsx`, confirm its rows/columns appear in Data, select two numeric columns, and confirm the Plot tab displays a labeled scatter chart with a grid.

- [ ] **Step 3: Validate persistence and deletion**

Save the current dataset with a description, refresh the Database tab, load the saved run, then confirm and delete it. Confirm the active dataset and plot clear after deleting the loaded run.

- [ ] **Step 4: Run regression suites and commit**

Run: `cargo test`
Expected: PASS for all core, import, and app-state tests.

```powershell
git add tests\app_state.rs
git commit -m "test: verify Rust desktop workflow"
```
