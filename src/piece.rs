use rand::{Rng, rngs::ThreadRng};

use crate::colour::Colour;

pub struct Piece {
    pub bitboard: u16,
    pub colour: Colour,
    pub x: u8,
    pub y: u8,
}

impl Piece {
    pub fn create_random(rng: &mut ThreadRng) -> Self {
        use Colour::*;
        let (bitboard, colour) = match rng.next_u32() % 7 {
            0 => (0b0000111100000000, Aqua),
            1 => (0b1000111000000000, Blue),
            2 => (0b0001011100000000, Orange),
            3 => (0b1100110000000000, Yellow),
            4 => (0b0110110000000000, Green),
            5 => (0b0100111000000000, Purple),
            6 => (0b1100011000000000, Red),
            _ => unreachable!(),
        };
        Piece {
            bitboard,
            colour,
            x: 0,
            y: 0,
        }
    }
    pub fn occupies(&self, x: i32, y: i32) -> bool {
        let px = x - self.x as i32;
        let py = y - self.y as i32;

        if px < 0 || px >= 4 || py < 0 || py >= 4 {
            return false;
        }

        let bit_index = py * 4 + px;
        (self.bitboard & (1 << bit_index)) != 0
    }
}
