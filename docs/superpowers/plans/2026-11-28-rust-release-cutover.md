# ThermoViz Rust Release and Cutover Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build and validate Rust executables for Windows, macOS, and Linux, switch the documented launch path to Rust, and remove Python runtime code only after parity is established.

**Architecture:** Add native CI jobs for each supported OS to test and build the same root Cargo crate, package each executable as a separate artifact, and keep final cutover limited to tracked Python application/dependency files and documentation. Do not alter currently untracked workspace artifacts.

**Tech Stack:** Cargo, GitHub Actions, Rust stable, the native GUI dependencies defined by the preceding plans.

**Spec:** [2026-11-28-rust-migration-design.md](../specs/2026-11-28-rust-migration-design.md)

**Prerequisites:** Complete [the Rust persistence core plan](2026-11-28-rust-persistence-core.md) and [the Rust desktop workflow plan](2026-11-28-rust-desktop-workflow.md).

## Global Constraints

- The final application is one native Rust desktop application with no Python runtime, web server, or Python bridge.
- Preserve the existing SQLite database in place and keep tests away from the user's default database.
- Produce executable builds for Windows, macOS, and Linux; build and validate each platform on an appropriate native runner.
- The final user-facing run path launches Rust without Python; an installer is not required.
- Preserve `sample_data.xlsx` and existing user database data.
- Do not overwrite or repurpose the existing untracked migration artifacts.

## Review Focus

- OS-specific GUI build prerequisites: the CI matrix must run `cargo test` and a release build on Windows, macOS, and Linux.
- Platform home-directory resolution: run database-path tests on all native CI runners and assert the `.thermoviz/thermoviz.db` suffix.
- Runtime independence: a clean release runner must launch/check the Rust binary without installing Python.
- Artifact packaging: each OS job must upload the executable under an unambiguous platform-specific name.
- Existing Python-only user work in untracked files: keep `.github/copilot-instructions.md`, `migration-plan.md`, `rust/app-cases/rust-anything.json`, and `met.txt` untouched; if one must change for cutover, stop and request user authorization first.

---

### Task 1: Adding native multi-platform CI builds

**Files:**
- Create: `.github/workflows/rust-ci.yml`
- Create: `.github/workflows/rust-release.yml`
- Modify: `.gitignore`

**Interfaces:**
- Consumes: The complete Rust crate from the two prerequisite plans.
- Produces: CI checks and release artifacts for `windows-latest`, `macos-latest`, and `ubuntu-latest`.

- [ ] **Step 1: Write the CI workflow**

Create a pull-request and push workflow with a matrix of `windows-latest`, `macos-latest`, and `ubuntu-latest`. Install stable Rust, cache Cargo using `Cargo.lock`, and run formatting, tests, and a release build.

```yaml
strategy:
  fail-fast: false
  matrix:
    os: [windows-latest, macos-latest, ubuntu-latest]
steps:
  - uses: actions/checkout@v4
  - uses: dtolnay/rust-toolchain@stable
    with:
      components: rustfmt, clippy
  - run: cargo fmt --check
  - run: cargo test --locked
  - run: cargo build --release --locked
```

- [ ] **Step 2: Validate CI configuration and platform prerequisites**

Ensure each matrix job has the native libraries needed by the selected `eframe` backend. On Ubuntu, install the documented X11/Wayland and `pkg-config` build prerequisites before Cargo commands. Keep build artifacts in the runner workspace, not the repository.

- [ ] **Step 3: Write the release artifact workflow**

On a version tag, build on each native OS runner and upload one named archive per OS containing the release executable. Name artifacts `thermoviz-windows-x86_64.zip`, `thermoviz-macos-native.tar.gz`, and `thermoviz-linux-x86_64.tar.gz`; include executable permissions in the Linux/macOS archive.

- [ ] **Step 4: Ignore Rust build output**

Add `/target/` to `.gitignore`; do not add generated executables or CI caches to source control.

- [ ] **Step 5: Commit CI and packaging**

```powershell
git add .github\workflows\rust-ci.yml .github\workflows\rust-release.yml .gitignore
git commit -m "ci: build ThermoViz on supported platforms"
```

### Task 2: Updating user and contributor documentation

**Files:**
- Modify: `README.md`
- Modify: `AGENT.md`

**Interfaces:**
- Consumes: The Rust executable and workflow commands from Tasks 1 and the prerequisite plans.
- Produces: Accurate setup, test, run, database-location, and release-build instructions with no Python launch path.

- [ ] **Step 1: Replace the README setup and run instructions**

Document installing the Rust stable toolchain, running `cargo test`, starting development builds with `cargo run`, building with `cargo build --release`, and downloading the Windows/macOS/Linux artifact. Describe the existing Excel, table, plot, run-management, SQLite, and network data capabilities. Keep the existing database path and sample-data guidance.

- [ ] **Step 2: Replace Python-specific contributor instructions**

Update `AGENT.md` to describe the Rust crate layout, Cargo commands, temporary-database test convention, native GUI validation, and multi-platform CI. Remove obsolete `uv`, pytest, Tkinter, and Python runtime instructions.

- [ ] **Step 3: Check tracked documentation for stale launch commands**

Run: `git grep -n -E "uv run|pytest|Tkinter|Python 3" -- README.md AGENT.md`
Expected: No Python runtime or launch instructions remain in the two updated tracked documents.

- [ ] **Step 4: Commit documentation**

```powershell
git add README.md AGENT.md
git commit -m "docs: document Rust ThermoViz workflow"
```

### Task 3: Removing the Python application after compatibility gates pass

**Files:**
- Delete: `database.py`
- Delete: `ideal_gas_app.py`
- Delete: `test_imports.py`
- Delete: `tests/conftest.py`
- Delete: `tests/test_application_smoke.py`
- Delete: `tests/test_database_network.py`
- Delete: `tests/test_database_runs.py`
- Delete: `pyproject.toml`
- Delete: `uv.lock`
- Delete: `.python-version`
- Keep: `sample_data.xlsx`
- Keep: `tests/fixtures/python_compat.db`

**Interfaces:**
- Consumes: Passing Rust core, import, app-state, and native application acceptance checks.
- Produces: A source tree whose application, tests, and runtime dependencies are Rust-only while retaining the Python-produced compatibility database as test data.

- [ ] **Step 1: Re-run all pre-cutover acceptance checks**

Run:

```powershell
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Expected: All commands pass before any Python source or manifest is removed.

- [ ] **Step 2: Verify the native release builds on each platform**

Confirm the CI matrix produced an executable artifact for Windows, macOS, and Linux. Run the application and its manual import/plot/save/reload/delete smoke flow on a native machine for each platform; do not treat a cross-platform compile alone as GUI runtime verification.

- [ ] **Step 3: Remove tracked Python runtime and tests**

Delete only the listed tracked Python source, tests, and Python dependency files. Keep the Rust SQLite fixture and `sample_data.xlsx`. Do not modify untracked `.github/copilot-instructions.md`, `migration-plan.md`, `rust/app-cases/rust-anything.json`, or `met.txt`; pause and ask the user if a cutover change to any of them appears necessary.

- [ ] **Step 4: Verify the final Rust-only source tree**

Run:

```powershell
cargo test --locked
cargo build --release --locked
git grep -n -E "uv run|pytest|python .*ideal_gas_app|Tkinter" -- README.md AGENT.md src tests Cargo.toml
```

Expected: Cargo tests and build pass, and the tracked application/docs contain no Python start or test workflow.

- [ ] **Step 5: Commit the cutover**

```powershell
git add -A -- database.py ideal_gas_app.py test_imports.py tests pyproject.toml uv.lock .python-version README.md AGENT.md
git commit -m "refactor: complete Rust application cutover"
```
