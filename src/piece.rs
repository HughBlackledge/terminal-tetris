use rand::{Rng, rngs::ThreadRng};

use crate::colour::Colour;

pub struct Piece {
    pub bitmask: u16,
    pub colour: Colour,
    pub x: u8,
    pub y: u8,
    pub rotation: u8,
}

impl Piece {
    pub fn new(id: u32) -> Self {
        use Colour::*;
        let (bitmask, colour) = match id % 7 {
            0 => (0b0000111100000000, Aqua),
            // 1 => (0b0001011100000000, Blue),
            1 => (0b0000100011100000, Blue),
            2 => (0b0001011100000000, Orange),
            3 => (0b0011001100000000, Yellow),
            4 => (0b0110001100000000, Green),
            5 => (0b0010011100000000, Purple),
            6 => (0b0110001100000000, Red),
            _ => unreachable!(),
        };
        Piece {
            bitmask,
            colour,
            x: 0,
            y: 0,
            rotation: 0,
        }
    }
    pub fn create_random(rng: &mut ThreadRng) -> Self {
        Self::new(rng.next_u32())
    }
    pub fn occupies(&self, x: i32, y: i32) -> bool {
        let px = x - self.x as i32;
        let py = y - self.y as i32;

        if px < 0 || px >= 4 || py < 0 || py >= 4 {
            return false;
        }

        let bit_index = py * 4 + px;
        (self.bitmask & (1 << bit_index)) != 0
    }
    pub fn rotate(&mut self, direction: Direction) {
        let rotation = match direction {
            Direction::Left => self.rotation + 3,
            Direction::Right => self.rotation + 1,
        } % 4;
        self.set_rotation(rotation);
    }

    pub fn set_rotation(&mut self, rotation: u8) {
        self.bitmask = PIECES[self.colour as usize - 1][(rotation % 4) as usize];
        self.rotation = rotation;
    }
}

// This is used to generate the bitmasks for the rotation lookup table and so will show up as unused
#[allow(unused)]
fn rotate_cw(piece: u16) -> u16 {
    let mut result = 0u16;
    for row in 0..4i32 {
        for col in 0..4i32 {
            if piece & (1 << (row * 4 + col)) != 0 {
                // (row, col) -> (col, 3 - row)
                result |= 1 << (col * 4 + (3 - row));
            }
        }
    }
    result
}

const PIECES: [[u16; 4]; 7] = [
    [
        0b111100000000,
        0b10001000100010,
        0b11110000,
        0b100010001000100,
    ],
    [
        0b1011100000000,
        0b1000100011,
        0b11101000,
        0b1100010001000000,
    ],
    [
        0b1011100000000,
        0b1000100011,
        0b11101000,
        0b1100010001000000,
    ],
    [0b11001100000000, 0b110011, 0b11001100, 0b1100110000000000],
    [
        0b110001100000000,
        0b100110010,
        0b11000110,
        0b100110010000000,
    ],
    [
        0b10011100000000,
        0b1000110010,
        0b11100100,
        0b100110001000000,
    ],
    [
        0b110001100000000,
        0b100110010,
        0b11000110,
        0b100110010000000,
    ],
];

#[derive(Clone, Copy)]
pub enum Direction {
    Left,
    Right,
}

impl Direction {
    pub fn opposite(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

pub enum PieceModify {
    Move(Direction),
    Rotate(Direction),
}

// A test was used to do a one off generation of the rotation lookups because more elegant solutions didn't seem worth the time cost
#[test]
fn generate_rotation_lookup() {
    for i in 0..7 {
        let mut piece = Piece::new(i);
        print!("[0b{:0b}", piece.bitmask);
        for _ in 0..3 {
            piece.bitmask = rotate_cw(piece.bitmask);
            print!(",0b{:0b}", piece.bitmask);
        }
        println!("],");
    }
    assert!(false);
}
