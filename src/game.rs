use std::{
    ops::ControlFlow,
    time::{Duration, SystemTime},
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use rand::rngs::ThreadRng;

use crate::{
    board::{Board, TetrisBoard},
    piece::{Direction, Piece, PieceModify},
};

pub struct Game {
    board: Board,
    piece: Piece,
    rng: ThreadRng,
    pub score: u64,
    last_frame: SystemTime,
}

impl Game {
    pub fn empty() -> Self {
        let mut rng = rand::rng();
        let piece = Piece::create_random(&mut rng);
        Self {
            board: Board::empty(),
            piece,
            rng,
            score: 0,
            last_frame: SystemTime::now(),
        }
    }

    fn add_score(&mut self, cleared_lines: usize) {
        self.score += [0, 40, 100, 300, 1200][cleared_lines]
    }

    pub fn apply_delta_time(&self) -> ControlFlow<Box<dyn std::error::Error>, bool> {
        match self.last_frame.elapsed() {
            Err(e) => ControlFlow::Break(e.into()),
            Ok(elapsed) => ControlFlow::Continue(elapsed >= Duration::from_millis(800)),
        }
    }

    pub fn update(&mut self) -> ControlFlow<Result<(), Box<dyn std::error::Error>>, ()> {
        if self.apply_delta_time().map_break(Err)? {
            self.piece.y += 1;
            if self.board.collides(&self.piece) {
                self.piece.y -= 1;
                self.board.lock_piece(&mut self.piece);
                let cleared_lines = self.board.clear_lines();
                self.add_score(cleared_lines);
                self.piece = Piece::create_random(&mut self.rng);
                // Checks if the piece immediately hits the board top and thus the game ends
                if self.board.collides(&self.piece) {
                    return ControlFlow::Break(Ok(()));
                }
            }
            self.last_frame = SystemTime::now();
        }
        ControlFlow::Continue(())
    }
    fn modify_piece_state(&mut self, modify: PieceModify) {
        match modify {
            PieceModify::Move(Direction::Left) => {
                if self.piece.x > 0 {
                    self.piece.x -= 1;
                    if self.board.collides(&self.piece) {
                        self.piece.x += 1;
                    }
                }
            }
            PieceModify::Move(Direction::Right) => {
                self.piece.x += 1;
                if self.board.collides(&self.piece) {
                    self.piece.x -= 1;
                }
            }
            PieceModify::Rotate(direction) => {
                self.piece.rotate(direction);
                if self.board.collides(&self.piece) {
                    self.piece.rotate(direction.opposite());
                }
            }
        }
    }
    pub fn handle_keypress(&mut self, key_event: KeyEvent) -> ControlFlow<()> {
        match (key_event.code, key_event.modifiers) {
            (KeyCode::Left, _) => self.modify_piece_state(PieceModify::Move(Direction::Left)),
            (KeyCode::Right, _) => self.modify_piece_state(PieceModify::Move(Direction::Right)),
            (KeyCode::Char('z'), _) => {
                self.modify_piece_state(PieceModify::Rotate(Direction::Left))
            }
            (KeyCode::Char('x'), _) => {
                self.modify_piece_state(PieceModify::Rotate(Direction::Right))
            }
            (KeyCode::Char('c'), KeyModifiers::CONTROL) => return ControlFlow::Break(()),
            _ => {}
        }
        ControlFlow::Continue(())
    }

    pub fn display<'a>(&'a self) -> TetrisBoard<'a> {
        TetrisBoard::new(&self.board, &self.piece)
    }
}
