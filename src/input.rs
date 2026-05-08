use crossterm::event::{
    self, Event, KeyCode, KeyEvent as CrosstermKeyEvent, KeyEventKind, KeyModifiers,
    MouseButton as CrosstermMouseButton, MouseEvent as CrosstermMouseEvent, MouseEventKind,
};

use std::ffi::CString;
use std::io;

pub fn remap_dev_tty_to_stdin() {
    #[cfg(unix)]
    unsafe {
        let filename = CString::new("/dev/tty").unwrap();
        let path = CString::new("r").unwrap();
        let _ = libc::freopen(filename.as_ptr(), path.as_ptr(), libc_stdhandle::stdin());
    }

    #[cfg(windows)]
    unsafe {
        let filename = CString::new("CONIN$").unwrap();
        let path = CString::new("r").unwrap();
        let _ = libc::freopen(filename.as_ptr(), path.as_ptr(), libc_stdhandle::stdin());
    }
}

pub fn get_input() -> impl Iterator<Item = io::Result<TuiEvent>> {
    TuiInput
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Key {
    Backspace,
    Left,
    Right,
    Up,
    Down,
    Home,
    End,
    PageUp,
    PageDown,
    F(u8),
    Char(char),
    Ctrl(char),
    Esc,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MouseButton {
    Left,
    Right,
    Middle,
    WheelUp,
    WheelDown,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum MouseEvent {
    Press(MouseButton, u16, u16),
    Release(u16, u16),
    Hold(u16, u16),
}

fn map_key_event(key_event: CrosstermKeyEvent) -> Option<Key> {
    if key_event.kind == KeyEventKind::Release {
        return None;
    }

    if key_event.modifiers.contains(KeyModifiers::CONTROL) {
        if let KeyCode::Char(ch) = key_event.code {
            return Some(Key::Ctrl(ch.to_ascii_lowercase()));
        }
    }

    match key_event.code {
        KeyCode::Backspace => Some(Key::Backspace),
        KeyCode::Left => Some(Key::Left),
        KeyCode::Right => Some(Key::Right),
        KeyCode::Up => Some(Key::Up),
        KeyCode::Down => Some(Key::Down),
        KeyCode::Home => Some(Key::Home),
        KeyCode::End => Some(Key::End),
        KeyCode::PageUp => Some(Key::PageUp),
        KeyCode::PageDown => Some(Key::PageDown),
        KeyCode::Enter => Some(Key::Char('\n')),
        KeyCode::Esc => Some(Key::Esc),
        KeyCode::F(n) => Some(Key::F(n)),
        KeyCode::Char(ch) => Some(Key::Char(ch)),
        _ => None,
    }
}

fn map_mouse_button(button: CrosstermMouseButton) -> MouseButton {
    match button {
        CrosstermMouseButton::Left => MouseButton::Left,
        CrosstermMouseButton::Right => MouseButton::Right,
        CrosstermMouseButton::Middle => MouseButton::Middle,
    }
}

fn map_mouse_event(mouse_event: CrosstermMouseEvent) -> Option<MouseEvent> {
    let col = mouse_event.column.saturating_add(1);
    let row = mouse_event.row.saturating_add(1);

    match mouse_event.kind {
        MouseEventKind::Down(button) => Some(MouseEvent::Press(map_mouse_button(button), col, row)),
        MouseEventKind::Up(_) => Some(MouseEvent::Release(col, row)),
        MouseEventKind::Drag(_) | MouseEventKind::Moved => Some(MouseEvent::Hold(col, row)),
        MouseEventKind::ScrollUp => Some(MouseEvent::Press(MouseButton::WheelUp, col, row)),
        MouseEventKind::ScrollDown => Some(MouseEvent::Press(MouseButton::WheelDown, col, row)),
        MouseEventKind::ScrollLeft | MouseEventKind::ScrollRight => None,
    }
}

struct TuiInput;

impl Iterator for TuiInput {
    type Item = io::Result<TuiEvent>;

    fn next(&mut self) -> Option<io::Result<TuiEvent>> {
        loop {
            match event::read() {
                Ok(Event::Resize(_, _)) => return Some(Ok(TuiEvent::WinChEvent)),
                Ok(Event::Key(key_event)) => {
                    if let Some(key) = map_key_event(key_event) {
                        return Some(Ok(TuiEvent::KeyEvent(key)));
                    }
                }
                Ok(Event::Mouse(mouse_event)) => {
                    if let Some(mouse_event) = map_mouse_event(mouse_event) {
                        return Some(Ok(TuiEvent::MouseEvent(mouse_event)));
                    }
                }
                Ok(Event::Paste(data)) => return Some(Ok(TuiEvent::Unknown(data.into_bytes()))),
                Ok(_) => {}
                Err(err) => return Some(Err(err)),
            }
        }
    }
}

#[derive(Debug)]
pub enum TuiEvent {
    WinChEvent,
    KeyEvent(Key),
    MouseEvent(MouseEvent),
    Unknown(Vec<u8>),
}
