mod board;
mod colour;
mod game;
mod piece;

use std::{
    ops::ControlFlow,
    sync::mpsc::{TryRecvError, channel},
    time::Duration,
};

pub enum PieceModify {
    Left,
    Right,
    Rotate,
}

use std::io::stdout;

use crossterm::{ExecutableCommand, cursor::SavePosition, terminal};

use crossterm::event::{Event, poll, read};

use ctrlc::set_handler;

use crate::game::Game;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    terminal::enable_raw_mode()?;
    let (tx, rx) = channel();
    set_handler(move || {
        println!("Exiting...");
        if let Err(e) = tx.send(()) {
            eprintln!("{e}");
        }
    })?;
    let mut stdout = stdout();
    let mut game = Game::empty();
    stdout.execute(SavePosition).unwrap();

    loop {
        game.render(&mut stdout)?;
        // Might need to modify since getting input can speed up the movement of the piece
        if poll(Duration::from_millis(500))? {
            match read()? {
                Event::Key(event) => {
                    if game.handle_keypress(event).is_break() {
                        println!("Exiting...\r");
                        break;
                    }
                }
                _ => {}
            }
        }
        if matches!(game.update(), ControlFlow::Break(())) {
            break;
        }
        match rx.try_recv() {
            Ok(()) => break,
            Err(TryRecvError::Disconnected) => {
                eprintln!("Channel disconnected");
                break;
            }
            _ => {}
        }
    }
    terminal::disable_raw_mode()?;
    Ok(())
}
