use ratatui::{buffer::Buffer, layout::Rect, style::Color, widgets::Widget};

const COMPLETE_ROW: u16 = (1 << 11) - 1;

use crate::{colour::Colour, piece::Piece};

pub struct Board {
    lines: [u16; 20],
    colours: [[Colour; 10]; 20],
}

impl Board {
    pub fn empty() -> Self {
        let mut lines: [u16; _] = Default::default();
        // Add collision bits to right side
        lines.iter_mut().for_each(|line| *line |= 1 << 10);
        let colours: [[Colour; 10]; 20] = Default::default();
        Self::from(lines, colours)
    }

    // TODO: I should add some way of ensuring colours match bitboard
    #[allow(unused)]
    pub fn from(lines: [u16; 20], colours: [[Colour; 10]; 20]) -> Self {
        Self { lines, colours }
    }

    fn occupied(&self, x: usize, y: usize) -> bool {
        (self.lines[y] & (1 << x)) != 0
    }

    fn cell_colour(&self, x: usize, y: usize, piece: &Piece) -> Option<Colour> {
        let px = x as i32;
        let py = y as i32;
        if piece.occupies(px, py) {
            return Some(piece.colour);
        }
        if self.occupied(x, y) {
            return Some(self.colours[y][x]);
        }

        None
    }
    pub fn collides(&self, piece: &Piece) -> bool {
        let mask = piece.bitmask;

        for py in 0..4 {
            // isolate the 4 bits associated with the given y value (0xF == 0b1111)
            let row = (mask >> (py * 4)) & 0xF;
            if row == 0 {
                continue;
            }

            let board_y = piece.y as i32 + py;
            let shifted = row << piece.x;

            if board_y >= 20 || self.lines[board_y as usize] & shifted != 0 {
                return true;
            }
        }
        false
    }

    pub fn lock_piece(&mut self, piece: &mut Piece) {
        let mask = piece.bitmask;

        for py in 0..4 {
            let board_y = piece.y as i32 + py;

            // outside bottom/top safety
            if board_y < 0 || board_y >= 20 {
                continue;
            }

            let row_bits = ((mask >> (py * 4)) & 0xF) as u16;

            if row_bits == 0 {
                continue;
            }

            let shifted = row_bits << piece.x;

            let y = board_y as usize;

            // merge occupancy
            self.lines[y] |= shifted;

            // write colours per cell
            for px in 0..4 {
                if (row_bits & (1 << px)) != 0 {
                    let x = piece.x as usize + px;
                    if x < 10 {
                        self.colours[y][x] = piece.colour;
                    }
                }
            }
        }
    }

    pub fn clear_lines(&mut self) -> usize {
        let mut write = 19;
        let mut cleared = 0;

        for read in (0..20).rev() {
            if self.lines[read] == COMPLETE_ROW {
                cleared += 1;
            } else {
                self.lines[write] = self.lines[read];
                self.colours[write] = self.colours[read];
                write = write.saturating_sub(1);
            }
        }

        for y in 0..cleared {
            self.lines[y] = 0;
            self.colours[y] = [Colour::None; 10];
        }
        // if cleared > 0 {
        //     println!("{cleared}");
        // }
        cleared
    }
}

pub struct TetrisBoard<'a> {
    board: &'a Board,
    piece: &'a Piece,
}

impl<'a> TetrisBoard<'a> {
    pub fn new(board: &'a Board, piece: &'a Piece) -> Self {
        Self { board, piece }
    }
    fn cell_colour(&self, x: usize, y: usize, piece: &Piece) -> Option<Colour> {
        self.board.cell_colour(x, y, piece)
    }
    fn draw_cell(&self, buf: &mut Buffer, area: Rect, x: u16, y: u16, color: Color, c: char) {
        buf[(x + area.left(), y + area.top())]
            .set_bg(color)
            .set_fg(color)
            .set_char(c);
    }
}

impl<'a> Widget for TetrisBoard<'a> {
    fn render(self, area: Rect, buf: &mut Buffer)
    where
        Self: Sized,
    {
        for y in 0..20 {
            for x in 0..10 {
                match self
                    .cell_colour(x as usize, y as usize, self.piece)
                    .map(Colour::into_ratatui)
                {
                    Some(c) => {
                        self.draw_cell(buf, area, 2 * x, y, c, '[');
                        self.draw_cell(buf, area, 2 * x + 1, y, c, ']');
                    }
                    None => {
                        self.draw_cell(buf, area, 2 * x, y, Color::Reset, '.');
                        self.draw_cell(buf, area, 2 * x + 1, y, Color::Reset, ' ');
                    }
                }
            }
        }
    }
}
