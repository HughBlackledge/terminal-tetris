mod board;
mod colour;
mod game;
mod piece;

use std::{
    ops::ControlFlow,
    sync::mpsc::{TryRecvError, channel},
    time::{Duration, SystemTime},
};

use crossterm::event::{Event, poll, read};

use ctrlc::set_handler;

use crate::game::Game;

use ratatui::{DefaultTerminal, prelude::*, widgets::Block};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    color_eyre::install()?;
    ratatui::run(app)?;
    Ok(())
}

fn app(terminal: &mut DefaultTerminal) -> Result<(), Box<dyn std::error::Error>> {
    let (tx, rx) = channel();
    set_handler(move || {
        println!("Exiting...");
        if let Err(e) = tx.send(()) {
            eprintln!("{e}");
        }
    })?;
    let mut game = Game::empty();
    loop {
        if poll(Duration::from_millis(16))? {
            match read()? {
                Event::Key(event) => {
                    if game.handle_keypress(event).is_break() {
                        println!("Exiting...\r");
                        break Ok(());
                    }
                }
                _ => {}
            }
        }
        terminal.draw(|frame| {
            let board = Block::bordered()
                .border_set(symbols::border::DOUBLE)
                .title(format!("score {}", game.score));
            let [mut board_area, _ui] =
                Layout::horizontal([Constraint::Length(22), Constraint::Length(10)])
                    .areas(frame.area());
            board_area = board_area.centered_vertically(Constraint::Length(22));
            frame.render_widget(board, board_area);
            frame.render_widget(game.display(), board_area.inner(Margin::new(1, 1)));
        })?;
        if let ControlFlow::Break(reason) = game.update() {
            break reason;
        }
        match rx.try_recv() {
            Ok(()) => break Ok(()),
            Err(TryRecvError::Disconnected) => {
                break Err("Channel disconnected")?;
            }
            _ => {}
        }
    }
}
