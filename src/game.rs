use rand::Rng;

/// A single cell on the board.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Empty,
    Filled,
}

/// The playing field.
pub struct Board {
    pub width: usize,
    pub height: usize,
    cells: Vec<Cell>,
}

impl Board {
    pub fn new(width: usize, height: usize) -> Board {
        Board {
            width,
            height,
            cells: vec![Cell::Empty; width * height],
        }
    }

    /// Get the cell at (row, col). Returns None if out of bounds.
    pub fn get(&self, row: usize, col: usize) -> Option<&Cell> {
        if row < self.height && col < self.width {
            Some(&self.cells[row * self.width + col])
        } else {
            None
        }
    }

    /// Set the cell at (row, col). Returns false if out of bounds.
    pub fn set(&mut self, row: usize, col: usize, cell: Cell) -> bool {
        if row < self.height && col < self.width {
            self.cells[row * self.width + col] = cell;
            true
        } else {
            false
        }
    }

    /// Check if a piece can be placed at the given position.
    pub fn can_place(&self, piece: &Piece, row: isize, col: isize) -> bool {
        for &(dr, dc) in &piece.cells {
            let r = row + dr;
            let c = col + dc;
            if r < 0 || r >= self.height as isize || c < 0 || c >= self.width as isize {
                return false;
            }
            match self.get(r as usize, c as usize) {
                Some(Cell::Filled) => return false,
                _ => {}
            }
        }
        true
    }

    /// Place a piece on the board.
    pub fn place_piece(&mut self, piece: &Piece, row: isize, col: isize) {
        for &(dr, dc) in &piece.cells {
            let r = row + dr;
            let c = col + dc;
            if r >= 0 && r < self.height as isize && c >= 0 && c < self.width as isize {
                self.set(r as usize, c as usize, Cell::Filled);
            }
        }
    }

    /// Check for completed lines and clear them. Returns the number of lines cleared.
    pub fn clear_lines(&mut self) -> usize {
        let mut cleared = 0;
        for row in 0..self.height {
            let mut full = true;
            for col in 0..self.width {
                match self.get(row, col) {
                    Some(Cell::Empty) => {
                        full = false;
                        break;
                    }
                    _ => {}
                }
            }
            if full {
                // Shift all rows above this one down by one.
                for r in (0..row).rev() {
                    for col in 0..self.width {
                        let cell = self.get(r, col).unwrap();
                        self.set(r + 1, col, cell.clone());
                    }
                }
                // Clear the top row.
                for col in 0..self.width {
                    self.set(0, col, Cell::Empty);
                }
                cleared += 1;
            }
        }
        cleared
    }
}

/// A Tetris piece.
#[derive(Clone, Debug)]
pub struct Piece {
    pub name: &'static str,
    pub cells: Vec<(isize, isize)>,
    pub rotation: usize,
}

impl Piece {
    /// Create a piece with a given name and shape.
    pub fn new(name: &'static str, cells: Vec<(isize, isize)>) -> Piece {
        Piece {
            name,
            cells,
            rotation: 0,
        }
    }

    /// Rotate the piece 90 degrees clockwise.
    pub fn rotate(&mut self) {
        // Rotate each cell 90 degrees: (r, c) -> (c, -r)
        self.cells = self
            .cells
            .iter()
            .map(|(r, c)| (*c, -*r))
            .collect();
        self.rotation = (self.rotation + 1) % 4;
    }
}

/// Generate a random piece.
pub fn random_piece() -> Piece {
    let mut rng = rand::thread_rng();
    let pieces = vec![
        ("I", vec![(0, 0), (0, 1), (0, 2), (0, 3)]),
        ("O", vec![(0, 0), (0, 1), (1, 0), (1, 1)]),
        ("T", vec![(0, 0), (0, 1), (0, 2), (1, 1)]),
        ("S", vec![(0, 1), (0, 2), (1, 0), (1, 1)]),
        ("Z", vec![(0, 0), (0, 1), (1, 1), (1, 2)]),
        ("J", vec![(0, 0), (0, 1), (0, 2), (1, 0)]),
        ("L", vec![(0, 0), (0, 1), (0, 2), (1, 2)]),
    ];
    let idx = rng.gen_range(0..pieces.len());
    let (name, cells) = pieces[idx].clone();
    Piece::new(name, cells)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_line_is_cleared_and_rows_above_shift_down() {
        let mut board = Board::new(10, 20);
        // Fill the bottom row completely, plus a marker above it.
        for col in 0..board.width {
            board.set(board.height - 1, col, Cell::Filled);
        }
        board.set(board.height - 2, 3, Cell::Filled);

        assert_eq!(board.clear_lines(), 1);

        // The marker row shifted down into the vacated row.
        assert_eq!(board.get(board.height - 1, 3), Some(&Cell::Filled));
        // The cleared row is now empty everywhere else.
        for col in 0..board.width {
            if col != 3 {
                assert_eq!(board.get(board.height - 1, col), Some(&Cell::Empty));
            }
        }
        // The marker's old row is empty again.
        assert_eq!(board.get(board.height - 2, 3), Some(&Cell::Empty));
    }

    #[test]
    fn two_full_lines_cleared_at_once() {
        let mut board = Board::new(10, 20);
        for row in board.height - 2..board.height {
            for col in 0..board.width {
                board.set(row, col, Cell::Filled);
            }
        }
        assert_eq!(board.clear_lines(), 2);
        // Board is completely empty after clearing both rows.
        for row in 0..board.height {
            for col in 0..board.width {
                assert_eq!(board.get(row, col), Some(&Cell::Empty));
            }
        }
    }

    #[test]
    fn incomplete_line_is_not_cleared() {
        let mut board = Board::new(10, 20);
        for col in 0..board.width - 1 {
            board.set(board.height - 1, col, Cell::Filled);
        }
        assert_eq!(board.clear_lines(), 0);
        assert_eq!(board.get(board.height - 1, 0), Some(&Cell::Filled));
    }

    #[test]
    fn can_place_respects_bounds_and_filled_cells() {
        let mut board = Board::new(10, 20);
        let piece = Piece::new("Z", vec![(0, 0), (0, 1), (1, 1), (1, 2)]);

        // Fits in an empty board at the spawn position.
        assert!(board.can_place(&piece, 0, 4));
        // Out of bounds on every side.
        assert!(!board.can_place(&piece, -1, 4)); // above the top
        assert!(!board.can_place(&piece, 19, 4)); // bottom cell would be at row 20
        assert!(!board.can_place(&piece, 0, -1)); // cell at col -1
        assert!(!board.can_place(&piece, 0, 8)); // cell at col 10

        // Collides with a filled cell.
        board.set(1, 5, Cell::Filled);
        // At col 4 the piece's (1, 5) cell overlaps the filled cell.
        assert!(!board.can_place(&piece, 0, 4));
        // At col 2 the piece occupies (0,2),(0,3),(1,3),(1,4) — clear.
        assert!(board.can_place(&piece, 0, 2));
    }

    #[test]
    fn rotate_four_times_returns_to_original() {
        let mut piece = Piece::new("Z", vec![(0, 0), (0, 1), (1, 1), (1, 2)]);
        let original = piece.cells.clone();
        for _ in 0..4 {
            piece.rotate();
        }
        assert_eq!(piece.cells, original);
        assert_eq!(piece.rotation, 0);
    }

    #[test]
    fn rotated_z_locks_at_expected_cells() {
        // Mirrors the pty capture: a rotated Z piece at (row=17, col=1)
        // occupies (17,1), (18,0), (18,1), (19,0) and cannot fall further.
        let mut board = Board::new(10, 20);
        let mut piece = Piece::new("Z", vec![(0, 0), (0, 1), (1, 1), (1, 2)]);
        piece.rotate();

        assert!(board.can_place(&piece, 17, 1));
        assert!(!board.can_place(&piece, 18, 1)); // would extend below the board

        board.place_piece(&piece, 17, 1);
        assert_eq!(board.get(17, 1), Some(&Cell::Filled));
        assert_eq!(board.get(18, 0), Some(&Cell::Filled));
        assert_eq!(board.get(18, 1), Some(&Cell::Filled));
        assert_eq!(board.get(19, 0), Some(&Cell::Filled));
        // Cells outside the piece stay empty.
        assert_eq!(board.get(17, 0), Some(&Cell::Empty));
        assert_eq!(board.get(19, 1), Some(&Cell::Empty));
    }
}