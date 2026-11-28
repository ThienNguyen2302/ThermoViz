# Rust migration plan: ThermoViz (Python)

1 package, 2 source files (862 lines), 4 test files, 0 UI files, grouped into 2 units.

| Ready | Caution | Blocked | Keep in source language |
| ---: | ---: | ---: | ---: |
| 0 | 2 | 0 | 0 |

## Start here

No unit exports anything a bridge can carry yet: the units below expose constants, types or nothing a port could call.

## Order by package

Packages come after the workspace packages they use. Inside a package, port by wave: a unit's imports are in earlier waves.

### 1. thermoviz (`.`, portable, 4 test files)

| Wave | Unit | Status | Lines | Readiness | Bridge | Main risks |
| ---: | --- | --- | ---: | ---: | --- | --- |
| 0 | `database.py` | caution | 615 | 82 | PyO3 | Dynamic typing (20); Exceptions (2) |
| 1 | `ideal_gas_app.py` | caution | 247 | 92 | PyO3 | Dynamic typing (4); Exceptions (3) |

## PyPI dependencies

| Package | Units | Rust | Fit | Note |
| --- | ---: | --- | --- | --- |
| `numpy` | 2 | ndarray | partial | Broadcasting and dtype rules differ; check numerics. |
| `pandas` | 2 | polars | partial | Different API; port by behavior, not by call. |
| `matplotlib` | 1 | plotters | partial |  |

## Risk guide

- **Dynamic typing** (Medium): Values whose shape is checked at runtime need an explicit Rust enum or `serde_json::Value`.
- **Exceptions** (Low): Thrown errors become `Result`. Errors crossing the bridge must map back to the same JS error shape.
- **Clock and random numbers** (Low): Results that depend on the time or on random numbers differ on every run, so a plain recording cannot pin them down. Record with `record --pin-clock` (TS/JS with the napi bridge, Python): `Date.now()`, `new Date()` and `Math.random` (`time.time`, `datetime.now` and `random`) then return fixed values during record, diff and gate, and the port reads the same ones from `src/port/pinned.rs` (`now_ms()`, `random()`, a documented mulberry32). Or pass the time and the seed in as parameters.
