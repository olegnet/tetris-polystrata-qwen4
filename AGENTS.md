# Project Instructions

## Project Overview
- Terminal Tetris clone in Rust (`hello_world`, Rust edition 2024).
- Dependencies: `crossterm = "0.28"`, `rand = "0.8"`.
- Core files:
  - `src/main.rs`: game loop, raw mode, gravity tick, spawn/game-over logic.
  - `src/game.rs`: `Board` (10x20), `Piece`, rotation, `clear_lines`, `random_piece()`.
  - `src/render.rs`: `render_board<W: Write>`.
  - `src/input.rs`: `Action` enum and `key_to_action`.
  - `PROJECT_STATE.md`: current status, fixes applied, and next steps. Read this first at the start of a session.

## Build & Verification Workflow
- After every code edit, run `cargo check` using the shell tool and fix all compiler errors before responding.
- Run `cargo test` if tests are added or modified.
- Do not report a fix as complete until `cargo check` passes cleanly.
- Do not make git commits unless explicitly asked.

## Known Pitfalls (Do Not Reintroduce)
- **rand 0.8:** Keep `use rand::Rng;` in `src/game.rs` (`gen_range` requires the trait in scope).
- **crossterm 0.28:** Use `Color::DarkGrey` and `SetForegroundColor` (not `DarkGray` or `SetColor`).
- **macOS sandbox warnings:** Ignore `xcrun`/linker warnings about failing to create cache files under `/var/folders/.../T/`—this is environmental noise and should not be chased.

## Game Constants & Behavior
- Board size: 10x20
- Pieces: 7 standard tetrominoes
- Spawn position: row 0, col 4
- Gravity tick: 1000ms
- Scoring: +10 per cleared line
- Controls: `q` to quit