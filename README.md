# ThermoViz

ThermoViz is a native Rust desktop application for importing experimental data,
exploring relationships between variables, and managing runs in SQLite. It
launches directly as a desktop app; the run workflow does not require Python or
a web server.

## Features

- Import Excel workbooks (`.xlsx` and `.xls`) and inspect the first worksheet.
- View imported rows and columns in a data table.
- Choose columns for an interactive scatter plot.
- Save, reload, browse, and delete experimental runs.
- Store runs and application data in SQLite.
- Use the SQLite data layer for network data, including components,
  relationships, and measurements.

## Install Rust

Install the stable Rust toolchain using [rustup](https://rustup.rs/). Ensure
`rustc` and `cargo` are available in your terminal. If Rust is already
installed, update the stable toolchain with:

```shell
rustup toolchain install stable
rustup default stable
```

## Run and build

From the repository root:

```shell
cargo test
cargo run
cargo build --release
```

`cargo run` builds and launches the native desktop application. The release
executable is written to `target/release/` (`thermoviz.exe` on Windows and
`thermoviz` on macOS and Linux).

## Download a platform build

The tagged-release workflow builds on native Windows, macOS, and Linux runners
when a `v*` tag is pushed. Download the matching artifact from the Artifacts
section of that GitHub Actions workflow run:

| Platform | Artifact | Contents |
| --- | --- | --- |
| Windows x86_64 | `thermoviz-windows-x86_64.zip` | `thermoviz.exe` |
| macOS native runner | `thermoviz-macos-native.tar.gz` | `thermoviz` |
| Linux x86_64 | `thermoviz-linux-x86_64.tar.gz` | `thermoviz` |

These are workflow artifacts; this workflow does not publish GitHub Release
assets. No installer is required. Each platform's executable must be built and
validated on its appropriate native runner.

## Try the sample data

Keep the included `sample_data.xlsx` in the repository. Launch ThermoViz, use
the Excel import action to select that file, then review the imported table and
select X and Y columns to plot. Save the imported data as a run to try the
database run browser, reload, and delete actions.

## Database storage

By default, the app opens its SQLite database at the existing user-profile
location:

- Windows: `C:\Users\<username>\.thermoviz\thermoviz.db`
- macOS/Linux: `~/.thermoviz/thermoviz.db`

The application uses this database in place; do not remove or replace it when
upgrading. It stores run data and metadata, application state, and the network
data model (components, relationships, and measurements). Tests should use
temporary database files rather than this user database.

## Native GUI validation

On each target platform, run `cargo run` and manually verify that the native
window opens, `sample_data.xlsx` imports, the table displays the data, a
scatter plot can be made from selected columns, and runs can be saved, loaded,
and deleted. This manual acceptance check is separate from `cargo test`.

The Rust build, tests, and native GUI acceptance have not yet been validated
here; run these checks on a Rust-capable computer and use the platform-native
CI workflow before relying on a release build.

## License

MIT
