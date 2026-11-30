# ThermoViz agent guide

## Project

ThermoViz is a native Rust desktop application. The user-facing run path starts
the Rust executable directly and does not depend on a Python runtime, bridge,
or web server. The UI supports Excel import, a data table, scatter plotting,
and saving, browsing, loading, and deleting runs. SQLite also provides data
storage for network components, relationships, and measurements.

## Rust crate layout

- `Cargo.toml` and `Cargo.lock`: crate metadata and locked dependencies.
- `src/main.rs`: native desktop executable entry point.
- `src/lib.rs`: library module declarations and public exports.
- `src/app.rs`: native UI and application interaction.
- `src/app_state.rs`: UI state and application operations.
- `src/import.rs`: Excel workbook import.
- `src/model.rs`: tabular dataset model and validation.
- `src/database.rs`: SQLite persistence, run management, and network data.
- `tests/`: Rust integration tests for UI/state behavior, imports, datasets,
  run storage, and database compatibility/network behavior.
- `sample_data.xlsx`: sample workbook for manual import and GUI validation.
- `.github/workflows/rust-ci.yml`: cross-platform formatting, test, and build
  workflow.
- `.github/workflows/rust-release.yml`: tagged, platform-native release
  artifact builds.

## Cargo commands

Run these commands from the repository root with the stable Rust toolchain:

```shell
cargo fmt --check
cargo test
cargo run
cargo build --release
```

The CI workflow runs formatting, locked tests, and a locked release build on
native Windows, macOS, and Ubuntu runners. Keep the Cargo lockfile in sync
when dependencies change; CI consumes it with `--locked`.

The release workflow runs for pushed `v*` tags and uploads these GitHub Actions
artifacts: `thermoviz-windows-x86_64.zip`,
`thermoviz-macos-native.tar.gz`, and `thermoviz-linux-x86_64.tar.gz`. They
contain `thermoviz.exe` on Windows and `thermoviz` on macOS and Linux,
respectively. These are workflow artifacts, not published GitHub Release
assets.

## Database and test isolation

The normal application database remains at the existing user-profile path:

- Windows: `C:\Users\<username>\.thermoviz\thermoviz.db`
- macOS/Linux: `~/.thermoviz/thermoviz.db`

Preserve this database in place and preserve user data. Never use it as test
input or as a test database. Tests should create isolated temporary SQLite
databases (the Rust tests use `tempfile` and paths under the temporary
directory). Keep new tests on the same convention.

The SQLite layer stores runs and application state and supports network
components, relationships, and measurements. Maintain compatibility with the
existing database rather than moving or repurposing it.

## Native GUI validation

Tests and CI builds do not replace manual GUI acceptance. On an appropriate
native platform, start the app with `cargo run` and verify:

1. The native window opens and the Excel import action loads `sample_data.xlsx`.
2. The imported data appears in the table.
3. Selecting columns produces a scatter plot.
4. A run can be saved, found in the database view, reloaded, and deleted.

Build and validate each distributable on its appropriate native runner. Do not
describe Rust builds, tests, GUI acceptance, or release artifacts as validated
or published until those checks have actually completed.
