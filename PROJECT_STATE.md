# Project State — Terminal Tetris (hello_world)

Date saved: 2026-12-22 (updated after staircase-alignment fix). Build **passes** — zero errors, zero warnings. `cargo test`: **6/6 unit tests pass** (line clearing, collision, rotation). Automated pty layout test (raw-mode terminal emulator) confirmed all board rows are exactly 10 cells wide, none pushed right, and rows align vertically — the staircase bug is fixed. Interactive playtesting in a real terminal is the only remaining step.

## Goal

Rust terminal Tetris at `/Users/oleg/src/rust/test4`, playable via `cargo run`. All compile errors, the rotation desync bug, and the screen-scrolling rendering bug are fixed; remaining work is interactive gameplay verification and optional enhancements.

## Files

- `Cargo.toml`: package `hello_world`, edition 2024, deps `crossterm = "0.28"`, `rand = "0.8"`.
- `src/game.rs`: `Cell` (Empty/Filled), `Board` (10x20, `get`/`set`/`can_place`/`place_piece`/`clear_lines`), `Piece` (`name`, `cells: Vec<(isize, isize)>`, `rotation`; `rotate` mutates cells in place via `(r, c) -> (c, -r)`), `random_piece()` with 7 tetrominoes. Includes `#[cfg(test)] mod tests` with 6 unit tests: full line clears + shift down, two lines at once, incomplete line kept, `can_place` bounds/filled-cell checks (piece cells at (0,0),(0,1),(1,1),(1,2) — filled cell at (1,5) blocks col 4, col 2 is clear), 4 rotations return to original, rotated Z locks at expected cells.
- `src/render.rs`: `render_board<W: Write>(out, board, piece: Option<&Piece>, row, col, score)` — clears screen, colors current piece Magenta / settled cells DarkGrey, prints score + controls line. Empty cells render `░`, filled `█`. Pass `None` for a piece-less render (game-over screen).
- `src/input.rs`: `Action` enum + `key_to_action` (arrows/WASD/q). Unused `read_key()` deleted; imports narrowed to `crossterm::event::{KeyCode, KeyEvent}`.
- `src/main.rs`: game loop — raw mode, gravity per tick, lock/clear-lines, spawn-check game over, `event::poll(Duration::from_millis(1000))` (the poll timeout IS the gravity tick: one row per second, slowed 10× from the original 100 ms), `disable_raw_mode` on both exit paths. Call sites: main loop passes `Some(&piece)`, game-over screen passes `None`.

## Fixes applied (all verified in source)

1. `render.rs`: `render_board` is generic — `pub fn render_board<W: Write>(out: &mut W, ...)` (was `&mut dyn Write`, which broke `queue!`).
2. `render.rs`: imports `style::{Color, ResetColor, SetForegroundColor}`; call site uses `SetForegroundColor(if in_piece { Color::Magenta } else { Color::DarkGrey })`.
3. `game.rs` (`can_place` and `place_piece`): `for &(dr, dc) in &piece.cells {` in both.
4. `game.rs`: `let idx = rng.gen_range(0..pieces.len());` — `use rand::Rng;` on line 1 is **kept** (see Pitfalls).
5. `input.rs`: `read_key()` removed, import narrowed to `KeyCode, KeyEvent`.
6. `main.rs`: in-loop call is `render_board(&mut out, &board, &piece, row, col, score)?;`.
7. `main.rs`: trailing unreachable `disable_raw_mode()?; Ok(())` after the infinite `loop` deleted.
8. Extra: `write!(out, "{}", if filled || in_piece { "█" } else { "░" })?;` so the previously-unused `filled` binding is consumed and empty cells render distinctly.
9. **Rendering fix (screen-scrolling bug):** `render.rs` queues `Clear(ClearType::All)` followed by `cursor::MoveTo(0, 0)` every frame and calls `out.flush()` at the end, so every frame restarts at the top-left instead of scrolling. `main.rs` hides the cursor at startup (`cursor::Hide`) and restores it (`cursor::Show`) on both exit paths (quit and game over).
10. **Staircase fix (misaligned rows bug):** `enable_raw_mode()` (cfmakeraw) clears the terminal's `ONLCR` flag, so a bare `\n` advances the line WITHOUT returning to column 0 — every output line was pushed one column further right, producing a staircase. Fix: every line written by `render.rs` ends with explicit `\r\n`, and the game-over line in `main.rs` does too. **Do not reintroduce bare `\n` output while in raw mode.**

## Build output

`cargo build`: `Finished dev profile [unoptimized + debuginfo] target(s)`. The only 2 warnings are environmental — `xcrun`/linker messages about failing to create cache files under `/var/folders/.../T/` (sandbox denies writes there). **Not code problems; do not chase them.**

## Verification performed (automated, pty-based)

- pty capture via `script -q /dev/null ./target/debug/hello_world` with delayed keystrokes: game launches, renders pieces, `q` exits cleanly (exit 0).
- Frame timeline cross-checked: `aaa` moved Z piece to col 1; second `w` correctly reverted (collision-checked rotation); locked cells `(17,1),(18,0),(18,1),(19,0)` matched the rotated Z definition exactly; gravity tick and new-piece spawn behaved correctly.
- Frame parsing script: `/private/var/folders/6n/6dl1c30559j7r06lhrd9b_s40000gn/T/opencode/analyze2.py` (strips CSI, splits frames on `Score: \d+`, identifies filled cells by `█` vs `░`).
- Rendering-fix pty harness: `/private/var/folders/6n/6dl1c30559j7r06lhrd9b_s40000gn/T/opencode/pty_render_test.py` — confirmed `\x1b[2J` (clear) present, cursor hide `\x1b[?25l` present, home emitted after every clear, exit status 0. **Note:** crossterm's `MoveTo(0, 0)` emits the 1-based `\x1b[1;1H`, which IS the home position — an earlier script run flagged "not homed" only because it checked for 0-based forms. False negative; the code is correct.
- Staircase-fix layout harness: `/private/var/folders/6n/6dl1c30559j7r06lhrd9b_s40000gn/T/opencode/pty_layout_test.py` — a minimal terminal emulator with raw-mode newline semantics (`\n` = line feed only, no CR), replaying the pty output and snapshotting the screen at each clear. Result: 4 board frames captured; every row exactly 10 cells wide, no leading whitespace, rows aligned vertically, exit status 0. This is the harness that actually catches staircase/alignment bugs (the old one only checked for escape-sequence presence).
- `cargo test`: 6/6 pass (see `src/game.rs` tests).

## Session state (saved 2026-12-22, end of session)

- **Git:** all changes are uncommitted (`src/`, `Cargo.toml`, `Cargo.lock`, `PROJECT_STATE.md`, `AGENTS.md`, `.gitignore` are all untracked). No commits made — per project rules, do not commit unless explicitly asked.
- **Design decisions locked in this session:**
  - `Piece::rotate()` mutates `cells` in place via `(r, c) -> (c, -r)` (no normalization) and increments `rotation`; rendering uses `&piece.cells` directly. This avoids the original double-rotation desync between render and collision detection.
  - `render_board` takes `piece: Option<&Piece>` — `Some` in the game loop, `None` on the game-over screen.
  - Rotation is collision-checked in `main.rs`: if the new orientation doesn't fit, the backup piece is restored (no wall kicks — user declined).
  - `s`/`MoveDown` only moves down when `can_place(row+1)`; locking happens solely via the gravity tick, never on key press.
  - Unit tests in `game.rs` (`#[cfg(test)] mod tests`) cover line clearing deterministically — random pieces make line-clear verification impossible via pty alone.
- **Optional enhancements declined by user** (do not implement without asking again): gravity speed-up/levels, next-piece preview, hard drop, wall kicks.
- **Open threads:** none on the code side. The only outstanding item is the user's manual `cargo run` playtest in a real TTY.

## Next steps

1. **Interactive playtesting (final human check).** The game calls `enable_raw_mode()` and polls key events; it cannot be driven from a non-TTY environment. Run `cargo run` in a terminal and check: A/D or ←/→ move, S or ↓ drop, W or ↑ rotate, Q quit, score +10 per cleared line, game over when a new piece can't spawn at row 0 / col 4.
2. Optional enhancements — user declined for now (gravity speed-up with level, next-piece preview, hard drop, wall kicks on rotation). Do not implement without asking again.
3. If the user asks to commit: stage all untracked files listed under Session state; the repo has no commits yet (all files untracked, not modified-tracked).

## Pitfalls

- **`use rand::Rng;` must stay.** An earlier note claimed it should be dropped to avoid an unused-import warning. That's wrong: `gen_range` is a trait method requiring `Rng` in scope; removing it produces an unresolved-method error. The import is used, so there is no warning either way.
- **crossterm spelling:** `Color::DarkGrey` (British), not `DarkGray`; the command is `SetForegroundColor`, not `SetColor` (which does not exist in crossterm 0.28).
- **grep gotcha:** an `include_pattern` like `src/*.rs` may return no matches even when the code is correct — the pattern matches the full path including the project root. Omit `include_pattern` or use a broader glob before concluding a fix isn't applied.
- **Raw mode kills ONLCR:** `enable_raw_mode()` (cfmakeraw) clears the `ONLCR` output flag, so `\n` alone does NOT return the cursor to column 0. Any output line written with a bare `\n` will be staircase-shifted one column per line. Always write `\r\n` (or emit an explicit `MoveTo`) while raw mode is active.
