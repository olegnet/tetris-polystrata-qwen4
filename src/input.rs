use crossterm::event::{KeyCode, KeyEvent};

/// A game action triggered by a key press.
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    MoveLeft,
    MoveRight,
    MoveDown,
    Rotate,
    Quit,
}

/// Map a keyboard event to a game action.
pub fn key_to_action(key: KeyEvent) -> Option<Action> {
    match key.code {
        KeyCode::Left => Some(Action::MoveLeft),
        KeyCode::Right => Some(Action::MoveRight),
        KeyCode::Down => Some(Action::MoveDown),
        KeyCode::Up => Some(Action::Rotate),
        KeyCode::Char('a') => Some(Action::MoveLeft),
        KeyCode::Char('d') => Some(Action::MoveRight),
        KeyCode::Char('s') => Some(Action::MoveDown),
        KeyCode::Char('w') => Some(Action::Rotate),
        KeyCode::Char('q') => Some(Action::Quit),
        _ => None,
    }
}