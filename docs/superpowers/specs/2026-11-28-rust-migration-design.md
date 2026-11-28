# ThermoViz Rust Migration Design

## Status

Conversational design approved on 2026-11-28. This document defines the
target and migration boundaries; it is not an implementation plan.

## Purpose

Replace the Python implementation of ThermoViz with a Rust desktop
application while preserving the current user workflows and existing local
data. The final application must run without a Python runtime and provide
builds for Windows, macOS, and Linux.

## Goals

- Preserve the desktop workflow for importing Excel workbooks, inspecting
  tabular data, plotting selected columns, and saving, listing, loading, and
  deleting runs.
- Preserve the existing SQLite database in place, including its schema,
  stored run payloads, and legacy relationship-schema migration behavior.
- Port all existing database-layer capabilities, including components,
  relationships, measurements, and application state, even though these
  capabilities do not currently have UI workflows.
- Keep the product local-first with no server or network requirement.
- Deliver a Rust-only runtime and executable builds for Windows, macOS, and
  Linux.

## Non-goals

- Adding network visualization, physical simulation, or other product
  features not present in the current application.
- Changing the product's user-facing workflow or replacing SQLite.
- Requiring an installer as part of this migration.
- Removing the Python application before Rust parity and compatibility
  checks pass.

## Existing Product Contract

ThermoViz currently has a Tkinter desktop UI and a SQLite data layer. Users
can load `.xlsx` and `.xls` workbooks, view the active data in a table, select
columns for a scatter plot, and save, browse, reload, or delete experimental
runs. The UI has Plot, Data, and Database tabs. Cancelled dialogs do not
perform an operation; invalid or failed operations provide contextual
feedback.

The database layer also provides CRUD and query operations for network
components, directed relationships, measurements, and JSON application
state. It enforces foreign keys, relationship self-loop constraints,
cascade/set-null behavior, and indexes. Initialization includes migration
logic for a legacy relationship schema.

The default database location is `~/.thermoviz/thermoviz.db`, resolved under
the current user's home directory on each supported operating system. Run
records store DataFrame content and metadata in JSON fields, including
`data_json`, `columns_json`, and `shape_json`.

## Target Architecture

The final application is one native Rust desktop application with no Python
runtime, web server, or Python bridge.

- `eframe`/`egui` provide the desktop window and the Plot, Data, and Database
  tabs.
- `egui_extras` provides a scrollable data table; `egui_plot` provides the
  scatter plot.
- `rfd` provides native file dialogs.
- `calamine` reads `.xlsx` and `.xls` workbooks.
- `rusqlite` owns SQLite connections, schema initialization, migrations, and
  queries.
- `serde`/`serde_json` handle persisted JSON values and payloads.

Keep the application in one Rust crate with focused modules for UI,
tabular data/import, plotting, and persistence. Use a typed in-memory table
model to serve the UI and plot while preserving the current database JSON
contract; do not introduce a dataframe dependency unless implementation
evidence shows it is necessary.

## Persistence Compatibility

The Rust database layer uses the same default database path, table and
column contract, indexes, JSON payload shape, and referential-integrity
behavior as the current implementation. Existing databases must open without
a user-operated conversion step. Rust must also retain the existing
legacy-schema migration behavior.

Port the current database capabilities, including:

- Runs: add, retrieve, list newest-first, and delete.
- Components: add, retrieve, list, filter by type, update, and delete.
- Relationships: add, retrieve, list, query by component, delete, and
  neighbor/degree analysis.
- Measurements: add, retrieve by run or component with existing filters and
  ordering, and delete.
- App state: save and load JSON values by key.

Enable SQLite foreign-key enforcement on every relevant connection. Preserve
the current rules for self-loops, run-deletion cascades, and component/run
references becoming null. Do not silently substitute an empty or
success-shaped result when a database operation fails.

## User Workflow and Error Behavior

The Rust UI preserves the current three-tab workflow and the user's ability
to:

1. Open an Excel workbook.
2. Inspect its columns and rows.
3. Select X and Y columns and render a scatter plot.
4. Save the active dataset as a run.
5. Browse saved runs and load a selected run back into the active view.
6. Delete a saved run.

Preserve the current behavior that cancelling a dialog does nothing,
missing data or selections produce a warning, and import, plot, database, or
reconstruction failures are reported with operation context. Deleting the
currently active run clears the active view.

## Migration Sequence

Keep the current Python app runnable while implementing and validating Rust
alongside it. Do not overwrite or repurpose existing untracked migration
artifacts.

1. **Persistence parity:** Implement schema initialization, legacy migration,
   CRUD/query behavior, and JSON compatibility in Rust. Test Rust against a
   temporary SQLite fixture created by the Python implementation.
2. **Data and Excel parity:** Implement the tabular model and workbook import
   for `.xlsx` and `.xls`; cover empty, mixed, and multi-column datasets as
   supported by the existing behavior.
3. **Desktop parity:** Implement the three tabs, dialogs, scatter plotting,
   run browser, and error/confirmation feedback.
4. **Cutover:** Complete the acceptance checks, update user-facing setup and
   run documentation to Rust commands, and only then remove the Python
   runtime implementation and Python-only dependencies/tests.

## Validation and Acceptance

Rust automated tests must use temporary databases and cover:

- The expected tables and indexes, idempotent initialization, and legacy
  relationship-schema migration.
- Run metadata and JSON round trips, including empty and multi-column data;
  newest-first listing and deletion behavior.
- Component, relationship, measurement, and app-state operations and their
  filters/orderings.
- Self-loop rejection, foreign-key enforcement, cascade/set-null behavior,
  and neighbor/degree analysis.
- Reading an existing database fixture created by the Python implementation
  and retaining compatibility after Rust writes to it.
- Excel data parsing for both supported extensions and data suitable for
  table display and plotting.

Before cutover, manually validate the end-to-end desktop flow: open
`sample_data.xlsx`, inspect data, plot selected columns, save a run, reload
it, and delete it. Tests must never use or modify the user's default
`~/.thermoviz/thermoviz.db`.

The release build must produce an executable for each of Windows, macOS, and
Linux that does not require Python. Build and validate each platform on an
appropriate native runner; a successful Windows build alone does not
establish that the other platforms' GUI applications run correctly. An
installer is outside this migration's acceptance scope.

## Documentation and Cutover

Update the README and development instructions to describe the Rust toolchain,
tests, run command, and platform release builds. The final user-facing run
path must launch the Rust application without Python. Preserve the sample
workbook and existing database data.
