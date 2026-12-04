# 🏠 OopsBook

A fun Rust-based house management system for tracking healthy and broken houses, managing repairs, and coordinating processes.

## Demo 

![DEMO](docs/gifs/demo.gif)

## Features

- Modular and organized project structure
- Thread synchronization using `DynamicBarrier`
- Process management and movement tracking
- Point management and repair mechanisms
- Random broken-point generation
- Unit and integration tests

## Project Structure

```text
.
├── Cargo.lock
├── Cargo.toml
├── .gitignore
├── Makefile
├── README.md
├── src
│   ├── colors.rs
│   ├── dynamic_barrier.rs
│   ├── lib.rs
│   ├── macros.rs
│   ├── main.rs
│   ├── point.rs
│   ├── process.rs
│   └── world.rs
└── tests
    └── world_integration_test.rs
```

## Requirements

- Rust

## Commands

All project commands are defined in the `Makefile`.

To see the list of available commands and their descriptions, run:

```bash
make help
```

## Test Coverage

The project uses `cargo-llvm-cov` to measure code coverage and evaluate the effectiveness of the test suite.

### Coverage Report

The following table shows the code coverage results:

| File | Regions | Region Coverage | Functions | Function Coverage | Lines | Line Coverage |
|---|---:|---:|---:|---:|---:|---:|
| `dynamic_barrier.rs` | 130/130 | 100.00% | 13/13 | 100.00% | 84/84 | 100.00% |
| `macros.rs` | 2/2 | 100.00% | 1/1 | 100.00% | 1/1 | 100.00% |
| `main.rs` | 0/39 | 0.00% | 0/1 | 0.00% | 0/14 | 0.00% |
| `point.rs` | 219/219 | 100.00% | 26/26 | 100.00% | 124/124 | 100.00% |
| `process.rs` | 356/356 | 100.00% | 36/36 | 100.00% | 208/208 | 100.00% |
| `world.rs` | 186/195 | 95.38% | 13/13 | 100.00% | 126/131 | 96.18% |
| **TOTAL** | **893/941** | **94.90%** | **89/90** | **98.89%** | **543/562** | **96.62%** |

### Coverage Summary

- **Region Coverage:** 94.90%
- **Function Coverage:** 98.89%
- **Line Coverage:** 96.62%