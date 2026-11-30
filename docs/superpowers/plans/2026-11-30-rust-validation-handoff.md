# ThermoViz Rust Validation and Cutover Handoff

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Validate the existing Rust migration on a Rust-capable computer and complete the Python cutover only after every compatibility and native-platform gate passes.

**Architecture:** The root Cargo crate contains the Rust database, import, state, and native UI. Existing GitHub Actions workflows build on Windows, macOS, and Linux; preserve the Python application until automated checks, release artifacts, and the real native GUI workflows have been verified.

**Tech Stack:** Rust stable, Cargo, eframe/egui, SQLite, GitHub Actions.

**Related plans:** [Persistence core](2026-11-28-rust-persistence-core.md), [desktop workflow](2026-11-28-rust-desktop-workflow.md), and [release cutover](2026-11-28-rust-release-cutover.md). The design is [Rust migration](../specs/2026-11-28-rust-migration-design.md).

## Current state

- On 2026-11-30, branch `feat/rust-migration` and its remote both pointed to `5ee99f48e73d18a243487dfbde91b8b275d3cbf5`, which contains the Rust UI, workflows, and documentation. Verify the actual checkout and newer commits before starting; do not assume the plan file itself has been committed or pushed.
- Rust tests, formatting, Clippy, release builds, GitHub Actions results, and native GUI acceptance were **not validated** in the preceding session. Static review found no significant issues, but is not a substitute for these checks.
- Python application and test files are still present. `sample_data.xlsx` and `tests/fixtures/python_compat.db` must remain.
- The previous machine could not install Rust. This plan is intended for another machine where Rust and the required native build dependencies can be installed with the owner's permission.

## Global Constraints

- The final application is one native Rust desktop application with no Python runtime, web server, or Python bridge.
- Preserve the existing SQLite database in place and keep tests away from the user's default database.
- Produce executable builds for Windows, macOS, and Linux; build and validate each platform on an appropriate native runner.
- The final user-facing run path launches Rust without Python; an installer is not required.
- Preserve `sample_data.xlsx` and existing user database data.
- Do not overwrite or repurpose the existing untracked migration artifacts.
- Do not delete Python files until every automated check, all three platform artifacts, and manual native GUI acceptance on all three platforms pass.
- Do not push commits, create or push tags, or delete user files without explicit user authorization. If a necessary platform or authorization is unavailable, report the gate as blocked.

## File map

- `Cargo.toml`, `Cargo.lock`, `src/`, `tests/`: existing application and automated tests; modify only when a validation failure needs a focused fix.
- `src/database.rs`: default database path; add a path-only test without opening the real database.
- `sample_data.xlsx`, `tests/fixtures/python_compat.db`, `tests/fixtures/tiny.xls`: existing test and acceptance inputs; preserve them.
- `.github/workflows/rust-ci.yml`, `.github/workflows/rust-release.yml`: existing native CI and tag-triggered artifact builds; change only if actual validation reveals a defect.
- `README.md`, `AGENT.md`: Rust setup and contributor instructions; update only if validation changes their accuracy.
- Python cutover files are enumerated explicitly in Task 5.

---

### Task 1: Prepare a Rust-capable checkout and run local checks

**Files:**
- Read: `Cargo.toml`, `Cargo.lock`, `README.md`, `AGENT.md`
- Modify: only files required to fix a demonstrated validation failure.

**Interfaces:**
- Consumes: the committed Rust crate on `feat/rust-migration`.
- Produces: recorded local results for formatting, tests, Clippy, and release build.

- [ ] **Step 1: Confirm checkout and protect local work**

Run from the repository root:

```powershell
git status --short --branch
git --no-pager log -1 --oneline
git ls-files Cargo.toml Cargo.lock src tests sample_data.xlsx
```

Expected: the intended Rust files exist. Preserve any pre-existing local changes. If this handoff is absent on the other computer, first transfer this plan and any other uncommitted changes safely; a Git push includes only commits.

- [ ] **Step 2: Check the toolchain**

```powershell
rustc --version
cargo --version
rustup show active-toolchain
rustup component list --installed
```

Expected: a stable Rust toolchain with `rustfmt` and `clippy`. If absent, ask the computer owner before installing Rust or components. On Windows, ensure the MSVC C++ build tools are available; on Ubuntu, use the native dependencies listed in `.github/workflows/rust-ci.yml`. Never install tools or packages without the owner's approval.

- [ ] **Step 3: Run the acceptance commands individually**

```powershell
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Expected: each command exits with code 0. Record the OS, Rust version, commit SHA, command, and result. Tests must use temporary databases and must not open the user's default database.

- [ ] **Step 4: Diagnose and fix failures before proceeding**

If a command fails, use `superpowers:systematic-debugging` to identify its cause. For a behavior fix, write a focused failing test first, confirm the expected failure, implement the minimal fix, and rerun that test plus the commands in Step 3. If formatting alone fails, run `cargo fmt`, inspect the diff, and rerun Step 3. Do not silently relax the gates or delete Python files.

### Task 2: Verify default database path on each supported platform

**Files:**
- Modify and test: `src/database.rs`

**Interfaces:**
- Consumes: `directories::BaseDirs::new()` and existing `Database::open_default()`.
- Produces: private `default_database_path() -> Result<PathBuf, DatabaseError>` and a path-only unit test; `Database::open_default()` still opens the same path.

- [ ] **Step 1: Add a failing path-only test**

Append this test module to `src/database.rs`:

```rust
#[cfg(test)]
mod default_path_tests {
    use super::*;

    #[test]
    fn default_database_path_is_under_home_with_expected_suffix() {
        let home = BaseDirs::new().expect("home directory must be available");
        let path = default_database_path().expect("default path must be available");
        assert_eq!(
            path,
            home.home_dir().join(".thermoviz").join("thermoviz.db")
        );
        assert!(path.ends_with(Path::new(".thermoviz").join("thermoviz.db")));
    }
}
```

This test computes a path only: it must not open or create the user's database.

- [ ] **Step 2: Verify the test fails for the expected reason**

```powershell
cargo test --locked default_database_path_is_under_home_with_expected_suffix
```

Expected: compilation fails because `default_database_path` is not yet defined. If it already exists in the checkout, inspect the existing implementation and test instead of duplicating them.

- [ ] **Step 3: Extract path resolution without changing behavior**

Add the private helper below before `impl Database`, and replace only the body of `Database::open_default()`:

```rust
fn default_database_path() -> Result<PathBuf, DatabaseError> {
    let base_dirs = BaseDirs::new().ok_or(DatabaseError::HomeDirectory)?;
    Ok(base_dirs.home_dir().join(".thermoviz").join("thermoviz.db"))
}
```

```rust
pub fn open_default() -> Result<Self, DatabaseError> {
    Self::open(default_database_path()?)
}
```

- [ ] **Step 4: Verify the focused test and local gates**

```powershell
cargo fmt
cargo test --locked default_database_path_is_under_home_with_expected_suffix
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
```

Expected: all commands exit 0. Ensure this test runs in the Windows, macOS, and Ubuntu CI jobs in Task 3; do not replace it with a test that writes to the actual home database.

### Task 3: Verify native CI and release artifacts

**Files:**
- Read: `.github/workflows/rust-ci.yml`, `.github/workflows/rust-release.yml`
- Modify: those workflows only if an observed workflow failure requires a fix.

**Interfaces:**
- Consumes: the exact commit containing Tasks 1–2 and the existing GitHub Actions workflows.
- Produces: successful Windows, macOS, and Ubuntu CI results and three platform-specific release archives for the same commit.

- [ ] **Step 1: Inspect native CI results**

After obtaining authorization to commit and push any needed changes, inspect the `Rust CI` GitHub Actions run for that commit. Confirm all three `windows-latest`, `macos-latest`, and `ubuntu-latest` jobs ran `cargo fmt --check`, `cargo test --locked`, and `cargo build --release --locked` successfully. The path-only test from Task 2 must appear in each job's test run. Record the commit SHA, workflow run URL, and job results. CI builds alone do not upload release artifacts.

- [ ] **Step 2: Obtain release artifact evidence**

The existing `Rust Release Artifacts` workflow runs only on a pushed `v*` tag. Ask the user before creating or pushing a tag; do not reuse, move, or delete an existing tag. If authorization is granted, choose an unused tag with the user, point it at the exact validated commit, push it, and record the tag, commit SHA, and workflow run URL. If tagging or GitHub access is unavailable, leave this gate blocked.

Confirm the workflow succeeded on native Windows, macOS, and Ubuntu runners and uploaded:

- `thermoviz-windows-x86_64.zip`, containing `thermoviz.exe`.
- `thermoviz-macos-native.tar.gz`, containing `thermoviz`.
- `thermoviz-linux-x86_64.tar.gz`, containing `thermoviz`.

Download and inspect the archives on their target platforms. Verify the Unix executable bits are preserved after extraction, and record the macOS runner architecture rather than assuming a universal binary. These are Actions artifacts, not necessarily GitHub Release assets.

- [ ] **Step 3: Handle failed or unavailable platform jobs**

Inspect the failing job logs, identify the root cause, make only the necessary fix, and rerun the affected local checks and native jobs. Record the new commit and run URLs. Do not mark the gate complete using a cross-compile or a successful job on a different OS.

### Task 4: Perform native GUI acceptance on all three platforms

**Files:**
- Use: `sample_data.xlsx`, `tests/fixtures/tiny.xls`, the three release archives.
- Preserve: the existing user database and all sample/fixture files.

**Interfaces:**
- Consumes: artifacts from Task 3, on native Windows, macOS, and Linux machines with graphical sessions.
- Produces: an observed acceptance result per platform for import, table, plotting, save, reload, and deletion.

- [ ] **Step 1: Prepare an isolated GUI account on each platform**

The executable calls `Database::open_default()` and opens the current user's real `~/.thermoviz/thermoviz.db`. Run acceptance under a dedicated disposable OS user account with its own home directory, not the owner's normal account; do not assume setting `HOME` or `USERPROFILE` changes home-directory resolution on every OS. Verify the account and its database location before launching. If an isolated account or GUI is unavailable, stop and report that platform blocked.

- [ ] **Step 2: Launch the extracted release executable without a Python runtime**

On each native OS, use a clean environment where Python is not installed or available to the application, extract the platform's archive, and launch the executable. Verify the `Ideal Gas Law Explorer` window opens and has Plot, Data, and Database tabs. Record the OS, architecture, artifact name, commit SHA, and observed result; a compile alone does not satisfy this step.

- [ ] **Step 3: Verify import and plot**

Open `sample_data.xlsx`, inspect its displayed rows and columns in Data, choose two numeric columns, and display a labeled scatter plot with a grid. Open `tests/fixtures/tiny.xls` and verify the legacy workbook imports. Cancel an import dialog and confirm the currently loaded data remains unchanged.

- [ ] **Step 4: Verify persistence and cancellation**

Reload `sample_data.xlsx`; save it with a recognizable description, refresh the Database tab, select and reload the saved run, then cancel deletion and verify it remains. Confirm deletion and verify the active data and plot clear. Cancel the save-description dialog and verify no new run is created. Record pass/fail and details for each OS without recording user data or secrets.

- [ ] **Step 5: Resolve failures before cutover**

For any failure, record reproduction steps and use systematic debugging and focused tests to fix it. Rebuild and repeat the affected native CI, artifact, and GUI checks on the final commit. A missing native machine is a blocked gate, not a pass.

### Task 5: Remove Python only after all gates pass

**Files:**
- Delete only if tracked: `database.py`, `ideal_gas_app.py`, `test_imports.py`, `tests/conftest.py`, `tests/test_application_smoke.py`, `tests/test_database_network.py`, `tests/test_database_runs.py`, `pyproject.toml`, `uv.lock`, `.python-version`.
- Keep: `sample_data.xlsx`, `tests/fixtures/python_compat.db`, `tests/fixtures/tiny.xls`, Rust source and tests.
- Do not touch: `.github/copilot-instructions.md`, `migration-plan.md`, `rust/app-cases/rust-anything.json`, or `met.txt` if present.

**Interfaces:**
- Consumes: recorded passing results from Tasks 1–4 for the final commit.
- Produces: a Rust-only tracked runtime and test workflow, while retaining the Python-produced compatibility fixture.

- [ ] **Step 1: Check all gates and get authorization**

Confirm local formatting/tests/Clippy/release build passed, native CI and artifacts passed for all three OSes, and the full manual GUI flow passed on all three OSes. Ask the user before removing the Python files. If any result or authorization is missing, stop here; preserve the Python implementation.

- [ ] **Step 2: Remove only the specified tracked files**

Inspect the exact tracked list first:

```powershell
git ls-files -- database.py ideal_gas_app.py test_imports.py tests/conftest.py tests/test_application_smoke.py tests/test_database_network.py tests/test_database_runs.py pyproject.toml uv.lock .python-version
```

Remove only paths actually printed and authorized by the user. Do not delete `.python-version` if it is untracked, and do not use a broad `git add -A -- tests` that could stage unrelated work.

- [ ] **Step 3: Verify the final tree**

```powershell
cargo fmt --check
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
cargo build --release --locked
git grep -n -E "uv run|pytest|python .*ideal_gas_app|Tkinter" -- README.md AGENT.md src tests Cargo.toml
git status --short
```

Expected: Cargo commands exit 0; `git grep` reports no matches and returns exit code 1; status shows only intended changes. Verify `sample_data.xlsx`, `tests/fixtures/python_compat.db`, and `tests/fixtures/tiny.xls` still exist. Review the diff before staging. After user authorization, stage only exact intended files and commit with the repository-required `Co-authored-by: Copilot <223556219+Copilot@users.noreply.github.com>` trailer.

- [ ] **Step 4: Report evidence and any remaining blockers**

Report the final commit SHA, local command results, CI and release workflow URLs, each platform's GUI acceptance result, and whether Python cutover was performed. Never state that builds, artifacts, tests, or GUI acceptance passed without corresponding evidence.
