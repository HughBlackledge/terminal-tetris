use std::{
    io::{self, Stdout},
    ops::ControlFlow,
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rand::rngs::ThreadRng;

use crate::{PieceModify, board::Board, piece::Piece};

pub struct Game {
    board: Board,
    piece: Piece,
    rng: ThreadRng,
}

impl Game {
    pub fn empty() -> Self {
        let mut rng = rand::rng();
        let piece = Piece::create_random(&mut rng);
        Self {
            board: Board::empty(),
            piece,
            rng,
        }
    }
    pub fn render(&self, stdout: &mut Stdout) -> io::Result<()> {
        self.board.render(&self.piece, stdout)
    }
    pub fn update(&mut self) -> ControlFlow<()> {
        self.piece.y += 1;
        if self.board.collides(&self.piece) {
            self.piece.y -= 1;
            self.board.lock_piece(&mut self.piece);
            self.piece = Piece::create_random(&mut self.rng);
            // Checks if the piece immediately hits the board top and thus the game ends
            if self.board.collides(&self.piece) {
                return ControlFlow::Break(());
            }
        }
        ControlFlow::Continue(())
    }
    fn modify_piece_state(&mut self, modify: PieceModify) {
        match modify {
            PieceModify::Left => {
                if self.piece.x > 0 {
                    self.piece.x -= 1;
                    if self.board.collides(&self.piece) {
                        self.piece.x += 1;
                    }
                }
            }
            PieceModify::Right => {
                if self.piece.x < 5 {
                    self.piece.x += 1;
                    if self.board.collides(&self.piece) {
                        self.piece.x -= 1;
                    }
                }
            }
            PieceModify::Rotate => todo!(),
        }
    }
    pub fn handle_keypress(&mut self, key_event: KeyEvent) -> ControlFlow<()> {
        match (key_event.code, key_event.modifiers) {
            (KeyCode::Left, _) => self.modify_piece_state(PieceModify::Left),
            (KeyCode::Right, _) => self.modify_piece_state(PieceModify::Right),
            (KeyCode::Char('c'), KeyModifiers::CONTROL) => return ControlFlow::Break(()),
            _ => {}
        }
        ControlFlow::Continue(())
    }
}
