# ThermoViz agent guide

## What this project is

ThermoViz is a native Rust desktop application for exploring Excel datasets and storing runs in SQLite. Its database layer also supports network components, directed relationships, measurements, and JSON app state.

## Repository layout

- `src/app.rs`: native `eframe`/`egui` application and tabs.
- `src/app_state.rs`: testable application actions and plot state.
- `src/database.rs`: SQLite schema, migrations, CRUD, and queries.
- `src/import.rs`: `.xlsx` and `.xls` workbook import.
- `src/model.rs`: shared dataset and split-JSON model.
- `src/main.rs`: native entry point.
- `tests/`: Rust integration tests using temporary databases.
- `sample_data.xlsx`: sample validation workbook.
- `tests/fixtures/python_compat.db`: SQLite compatibility fixture.

## Working commands

```bash
cargo fmt
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
cargo run
```

## Architecture and data flow

1. `calamine` imports Excel workbooks into `Dataset`.
2. `AppState` owns the active dataset, source path, active run, and plot selections.
3. `ThermoVizApp` renders Plot, Data, and Database tabs.
4. `Database` persists compatible JSON run payloads and network records in SQLite.

Keep UI actions separate from SQL. Native widgets should call `AppState` methods; persistence and schema logic belong in `Database`.

## Conventions

- Use temporary databases in tests; never rely on `~/.thermoviz/thermoviz.db`.
- Preserve `data_json`, `columns_json`, `shape_json`, and `properties` JSON contracts.
- Preserve foreign keys, self-loop rejection, run cascades, and set-null behavior.
- Cancelled dialogs must not mutate state or database records.
- Build on native Windows, macOS, and Linux runners; a cross-build is not GUI runtime verification.

## Default database

Use `Database::open_default()` or no explicit path to resolve `~/.thermoviz/thermoviz.db` through the platform home directory.

## Manual validation

Run `cargo run`, open `sample_data.xlsx`, inspect Data, plot two numeric columns, save a run, reload it, and confirm deleting the active run clears the view.
