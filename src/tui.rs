use std::io;
use std::io::Write;

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use crossterm::execute;
use crossterm::terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen};

pub fn terminal_size() -> io::Result<(u16, u16)> {
    terminal::size()
}

pub struct TerminalSession {
    writer: Box<dyn Write>,
    raw_mode_active: bool,
    alternate_screen_active: bool,
    mouse_capture_active: bool,
    cursor_hidden: bool,
}

impl TerminalSession {
    pub fn new(writer: Box<dyn Write>) -> Self {
        TerminalSession {
            writer,
            raw_mode_active: false,
            alternate_screen_active: false,
            mouse_capture_active: false,
            cursor_hidden: false,
        }
    }

    pub fn enter_interactive_mode(&mut self) -> io::Result<()> {
        self.activate_raw_mode()?;
        self.enter_alternate_screen()?;
        self.enable_mouse_capture()?;
        self.hide_cursor()
    }

    pub fn restore_terminal(&mut self) -> io::Result<()> {
        self.show_cursor()?;
        self.disable_mouse_capture()?;
        self.leave_alternate_screen()?;
        self.suspend_raw_mode()?;
        self.flush()
    }

    pub fn activate_raw_mode(&mut self) -> io::Result<()> {
        if !self.raw_mode_active {
            terminal::enable_raw_mode()?;
            self.raw_mode_active = true;
        }
        Ok(())
    }

    pub fn suspend_raw_mode(&mut self) -> io::Result<()> {
        if self.raw_mode_active {
            terminal::disable_raw_mode()?;
            self.raw_mode_active = false;
        }
        Ok(())
    }

    pub fn enter_alternate_screen(&mut self) -> io::Result<()> {
        if !self.alternate_screen_active {
            execute!(self.writer.by_ref(), EnterAlternateScreen)?;
            self.alternate_screen_active = true;
        }
        Ok(())
    }

    pub fn leave_alternate_screen(&mut self) -> io::Result<()> {
        if self.alternate_screen_active {
            execute!(self.writer.by_ref(), LeaveAlternateScreen)?;
            self.alternate_screen_active = false;
        }
        Ok(())
    }

    pub fn enable_mouse_capture(&mut self) -> io::Result<()> {
        if !self.mouse_capture_active {
            execute!(self.writer.by_ref(), EnableMouseCapture)?;
            self.mouse_capture_active = true;
        }
        Ok(())
    }

    pub fn disable_mouse_capture(&mut self) -> io::Result<()> {
        if self.mouse_capture_active {
            execute!(self.writer.by_ref(), DisableMouseCapture)?;
            self.mouse_capture_active = false;
        }
        Ok(())
    }

    pub fn hide_cursor(&mut self) -> io::Result<()> {
        if !self.cursor_hidden {
            execute!(self.writer.by_ref(), Hide)?;
            self.cursor_hidden = true;
        }
        Ok(())
    }

    pub fn show_cursor(&mut self) -> io::Result<()> {
        if self.cursor_hidden {
            execute!(self.writer.by_ref(), Show)?;
            self.cursor_hidden = false;
        }
        Ok(())
    }

    pub fn clear_all(&mut self) -> io::Result<()> {
        execute!(self.writer.by_ref(), Clear(ClearType::All), MoveTo(0, 0))
    }
}

impl Write for TerminalSession {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.writer.write(buf)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        let _ = self.restore_terminal();
    }
}