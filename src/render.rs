use std::io::Write;
use crossterm::{
    cursor::MoveTo,
    queue,
    style::{Color, ResetColor, SetForegroundColor},
    terminal::{Clear, ClearType},
};
use crate::game::{Board, Cell, Piece};

/// Render the board with the current piece overlaid at (row, col), plus score.
/// Pass `piece: None` to render just the settled board (e.g. on game over).
pub fn render_board<W: Write>(
    out: &mut W,
    board: &Board,
    piece: Option<&Piece>,
    row: isize,
    col: isize,
    score: usize,
) -> std::io::Result<()> {
    // Clear the screen AND move the cursor back to the top-left.
    // Clear(ClearType::All) alone leaves the cursor wherever it was, so the
    // next frame's output starts mid-screen and the terminal scrolls.
    queue!(out, Clear(ClearType::All), MoveTo(0, 0))?;

    // `rotate()` already mutates `cells` in place, so render them directly.
    // Using `rotated_cells()` here would double-apply the rotation and make
    // the drawn piece disagree with collision detection.
    let piece_cells: &[(isize, isize)] = match piece {
        Some(p) => &p.cells,
        None => &[],
    };

    for r in 0..board.height {
        for c in 0..board.width {
            let filled = board
                .get(r, c)
                .map(|cell| matches!(cell, Cell::Filled))
                .unwrap_or(false);
            let in_piece = piece_cells.iter().any(|(dr, dc)| {
                row + *dr == r as isize && col + *dc == c as isize
            });
            let color = if in_piece {
                Color::Magenta
            } else if filled {
                Color::DarkGrey
            } else {
                Color::DarkGrey
            };
            queue!(out, SetForegroundColor(color), ResetColor)?;
            write!(out, "{}", if filled || in_piece { "█" } else { "░" })?;
        }
        // Raw mode (cfmakeraw) clears ONLCR, so "\n" moves down WITHOUT
        // returning to column 0 — that causes the staircase/scrolling look.
        // Always emit an explicit carriage return.
        write!(out, "\r\n")?;
    }

    write!(out, "Score: {}\r\n", score)?;
    if let Some(p) = piece {
        write!(out, "Current piece: {}\r\n", p.name)?;
    }
    write!(out, "Controls: A/D move, S drop, W rotate, Q quit\r\n")?;
    out.flush()?;
    Ok(())
}