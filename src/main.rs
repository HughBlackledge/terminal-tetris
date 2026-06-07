mod colour;
mod piece;

use colour::{Colour, RESET};
use piece::Piece;

use std::{
    io::{self, Stdout},
    ops::ControlFlow,
    thread::sleep,
    time::Duration,
};

use rand::rngs::ThreadRng;

struct Board {
    lines: [u16; 20],
    colours: [[Colour; 10]; 20],
    piece: Piece,
    rng: ThreadRng,
}

impl Board {
    fn empty() -> Self {
        let lines = Default::default();
        let colours: [[Colour; 10]; 20] = Default::default();
        Self::from(lines, colours)
    }

    // TODO: I should add some way of ensuring colours match bitboard
    #[allow(unused)]
    fn from(lines: [u16; 20], colours: [[Colour; 10]; 20]) -> Self {
        let mut rng = rand::rng();
        let piece = Piece::create_random(&mut rng);
        Self {
            lines,
            colours,
            piece,
            rng,
        }
    }

    fn occupied(&self, x: usize, y: usize) -> bool {
        (self.lines[y] & (1 << x)) != 0
    }

    fn cell_colour(&self, x: usize, y: usize) -> Option<Colour> {
        let px = x as i32;
        let py = y as i32;
        if self.piece.occupies(px, py) {
            return Some(self.piece.colour);
        }
        if self.occupied(x, y) {
            return Some(self.colours[y][x]);
        }

        None
    }
    fn collides(&self, piece: &Piece) -> bool {
        let mask = piece.bitboard;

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
    fn update(&mut self) -> ControlFlow<()> {
        self.piece.y += 1;
        if self.collides(&self.piece) {
            self.piece.y -= 1;
            self.lock_piece()?;
        }
        ControlFlow::Continue(())
    }

    fn lock_piece(&mut self) -> ControlFlow<()> {
        let piece = &self.piece;
        let mask = piece.bitboard;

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

        self.piece = Piece::create_random(&mut self.rng);
        // Checks if the piece immediately hits the board top and thus the game ends
        if self.collides(&self.piece) {
            return ControlFlow::Break(());
        }
        ControlFlow::Continue(())
    }
    fn render(&self, stdout: &mut Stdout) -> io::Result<()> {
        // Overwrite the previous board rather than printing under it
        stdout.execute(RestorePosition)?;
        for y in 0..20 {
            for x in 0..10 {
                match self.cell_colour(x, y) {
                    Some(c) => print!("{c}[]"),
                    None => print!("{RESET}. "),
                }
            }
            println!("{RESET}");
        }
        Ok(())
    }
}

use std::io::stdout;

use crossterm::{
    ExecutableCommand,
    cursor::{RestorePosition, SavePosition},
};

fn main() -> io::Result<()> {
    let mut stdout = stdout();
    let mut board = Board::empty();
    stdout.execute(SavePosition).unwrap();

    loop {
        board.render(&mut stdout)?;
        sleep(Duration::from_millis(40));
        if matches!(board.update(), ControlFlow::Break(())) {
            break;
        }
    }
    Ok(())
}
