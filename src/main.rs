mod game;
mod render;
mod input;

use std::io::Write;
use std::time::Duration;

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, poll};
use crossterm::queue;
use crossterm::terminal::{disable_raw_mode, enable_raw_mode};

use game::{Board, random_piece};
use input::{Action, key_to_action};
use render::render_board;

/// A simple terminal Tetris game.
fn main() -> std::io::Result<()> {
    // Enter raw mode so keyboard input is instant.
    enable_raw_mode()?;
    let mut out = std::io::stdout();
    // Hide the cursor for the whole game; restore it on exit.
    queue!(out, Hide)?;
    out.flush()?;

    let mut board = Board::new(10, 20);
    let mut piece = random_piece();
    let mut row: isize = 0; // spawn position
    let mut col: isize = 4;
    let mut score = 0usize;

    loop {
        // Gravity: try to move the piece down one row.
        if board.can_place(&piece, row + 1, col) {
            row += 1;
        } else {
            // Lock the piece in place and clear completed lines.
            board.place_piece(&piece, row, col);
            score += 10 * board.clear_lines();
            piece = random_piece();
            row = 0;
            col = 4;
            if !board.can_place(&piece, row, col) {
                // Game over: the new piece cannot spawn. Show the final
                // board without the unplaceable ghost piece.
                render_board(&mut out, &board, None, row, col, score)?;
                write!(out, "Game over!\r\n")?;
                queue!(out, Show)?;
                out.flush()?;
                disable_raw_mode()?;
                return Ok(());
            }
        }

        // Poll keyboard events with a timeout so the game keeps ticking.
        // The timeout IS the gravity tick: one row per 1000 ms. Input stays
        // instant because poll() returns as soon as a key arrives.
        if poll(Duration::from_millis(1000))? {
            let ev = event::read()?;
            match ev {
                Event::Key(key) => {
                    match key_to_action(key) {
                        Some(Action::MoveLeft) => {
                            if board.can_place(&piece, row, col - 1) {
                                col -= 1;
                            }
                        }
                        Some(Action::MoveRight) => {
                            if board.can_place(&piece, row, col + 1) {
                                col += 1;
                            }
                        }
                        Some(Action::MoveDown) => {
                            if board.can_place(&piece, row + 1, col) {
                                row += 1;
                            }
                        }
                        Some(Action::Rotate) => {
                            // Rotate; revert if the new orientation does not fit.
                            let backup = piece.clone();
                            piece.rotate();
                            if !board.can_place(&piece, row, col) {
                                piece = backup;
                            }
                        }
                        Some(Action::Quit) => {
                            queue!(out, Show)?;
                            out.flush()?;
                            disable_raw_mode()?;
                            return Ok(());
                        }
                        None => {}
                    }
                }
                _ => {}
            }
        }

        // Render the current state.
        render_board(&mut out, &board, Some(&piece), row, col, score)?;
    }
}