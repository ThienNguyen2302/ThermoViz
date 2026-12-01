# ThermoViz

ThermoViz is a native Rust desktop application for importing experimental data, exploring variables, plotting results, and storing runs in SQLite.

## What it does

- Import Excel workbooks (`.xlsx`, `.xls`)
- Display loaded datasets in a scrollable table
- Plot selected numeric columns as a scatter chart
- Save, browse, reload, and delete experimental runs
- Preserve the existing SQLite data and network-modeling records

## Requirements

- Rust stable toolchain
- A native desktop environment
- Platform GUI build prerequisites are handled in the CI workflows

## Setup

```bash
rustup toolchain install stable
rustup default stable
```

## Run from source

```bash
cargo run
```

Use the Plot, Data, and Database tabs to open workbooks, inspect data, choose chart columns, and manage saved runs.

## Release build

```bash
cargo build --release --locked
```

The executable is created in `target/release/`. Version tags produce platform-specific archives:

- `thermoviz-windows-x86_64.zip`
- `thermoviz-macos-native.tar.gz`
- `thermoviz-linux-x86_64.tar.gz`

## Database storage

When no database path is supplied, ThermoViz uses:

- Windows: `%USERPROFILE%\.thermoviz\thermoviz.db`
- macOS/Linux: `~/.thermoviz/thermoviz.db`

The database stores runs and metadata plus components, relationships, measurements, and app state. Existing Python-created databases remain compatible.

## Validation

```bash
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Tests use temporary SQLite databases and do not modify the default user database. `sample_data.xlsx` is provided for manual import, plotting, save, reload, and delete validation.

## Manual smoke test

1. Run `cargo run`.
2. Open `sample_data.xlsx`.
3. Inspect its rows and columns in Data.
4. Select two numeric columns in Plot.
5. Save a run with a description.
6. Reload the run from Database.
7. Delete the run and confirm the active view clears.

## License

MIT
