# Copilot instructions for ThermoViz

## Project snapshot

ThermoViz is a Python desktop application for exploring experimental data and eventually modeling physical systems as networks. The current app loads Excel files, plots selected columns in a Tkinter UI, and stores experimental runs in SQLite. The database layer already includes a richer schema for components, relationships, measurements, and app state beyond the original Ideal Gas Law workflow.

## Local workflow and commands

Use the repository's managed environment via `uv`.

- Install dependencies: `uv sync`
- Run the app: `uv run ideal_gas_app.py`
- Run the full Python test suite: `uv run pytest`
- Run a single test file: `uv run pytest tests/test_database_runs.py -q`
- Run one specific test function: `uv run pytest tests/test_database_network.py -k component_deletion -q`
- Run the import/Tkinter smoke check: `uv run python test_imports.py`

There is no dedicated lint or formatter configuration in the repo yet. Validation is primarily through `pytest` and the dependency/Tkinter smoke script in `test_imports.py`.

## Architecture

- `ideal_gas_app.py` is the UI entry point. It creates the main Tkinter window, tabs for Plot/Data/Database, and a Matplotlib canvas for plotting. `IdealGasApp` owns the DataFrame currently loaded in memory and delegates persistence to the database helper.
- `database.py` is the durable data layer. `ThermoVizDatabase` manages the SQLite schema for:
  - `runs`: saved experimental datasets and metadata
  - `network_components`: physical entities such as tanks, valves, sensors, and pipes
  - `network_relationships`: connections between components
  - `measurements`: time-series and observation data keyed by run and component
  - `app_state`: persisted session settings and app state
- The app's data flow is Excel file -> pandas DataFrame -> `ThermoVizDatabase.add_run()` / `get_run()` -> SQLite JSON payloads; the UI reads back from DB and rehydrates a DataFrame for display and plotting.
- `tests/` covers the database lifecycle, schema migration edge cases, and import smoke checks. The test fixtures use `tmp_path` to avoid touching the user-level database under `~/.thermoviz`.
- `sample_data.xlsx` is the canonical validation dataset for the Ideal Gas Law explorer workflow.

## Key conventions

- Prefer using `ThermoVizDatabase` for persistence instead of creating ad hoc SQLite logic in the UI layer.
- Treat the app as a Tkinter shell around a pandas-driven data model: load Excel data into a DataFrame, then query or persist it through the database helper.
- Keep GUI code and database code separate. Methods in `IdealGasApp` should orchestrate actions and present results; schema creation, inserts, deletes, and migration logic live in `database.py`.
- Preserve the existing JSON-based storage patterns when extending the schema: `properties`, `data_json`, `columns_json`, and `shape_json` are already part of the established contract.
- Be careful with headless/Tkinter execution. The repo includes a smoke script specifically to confirm dependency importability and Tkinter root creation without assuming a desktop display is available.
- When writing tests, use the existing fixture style in `tests/conftest.py` and keep temporary database files local to each test rather than relying on the default home-directory database.

## Repository-specific notes

- Requires Python `>=3.14` according to `pyproject.toml`.
- The app is intentionally local-first and stores user data under `~/.thermoviz/thermoviz.db` when no explicit database path is passed.
- The project is package-less (`[tool.uv] package = false`), so commands should be run with `uv run ...` rather than installing a project package into the environment.
- The database includes migration logic for legacy relationships schema changes; if you touch schema definitions, verify existing migration behavior and related tests.
