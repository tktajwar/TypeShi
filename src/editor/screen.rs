use std::io::{Write, stdout};

use crossterm::{cursor, queue};
use crossterm::style::Print;
use crossterm::terminal::size;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType,
    EnterAlternateScreen, LeaveAlternateScreen,
};

use super::buffer::FileBuffer;

pub struct TerminalScreen {
    pub width: u16,
    pub height: u16,
    pub needs_redraw: bool,
}

impl TerminalScreen {
    pub fn default() -> Self {
	let (width, height) = match size() {
	    Ok((width, height)) => (width, height),
	    _ => (32, 32),
	};

	Self {
	    width,
	    height,
	    needs_redraw: true,
	}
    }

    pub fn draw(&mut self, buffer: &FileBuffer) {
	if !self.needs_redraw { return };

	let mut lines_iter = buffer.lines(self.height as usize);
	let mut stdout = stdout();

	for i in 0..buffer.cursor_y {
	    let line = match lines_iter.next() {
		Some(line) => line,
		None => "~",
	    };
	    let _ = queue!(
		stdout,
		cursor::MoveTo( 0, i ),
		Clear(ClearType::CurrentLine),
		Print(line),
	    );
	}

	for i in buffer.cursor_y+1..self.height {
	    let line = match lines_iter.next() {
		Some(line) => line,
		None => "~",
	    };
	    let _ = queue!(
		stdout,
		cursor::MoveTo( 0, i ),
		Clear(ClearType::CurrentLine),
		Print(line),
	    );
	}

	let _ = queue!(
	    stdout,
	    cursor::MoveTo( 0, buffer.cursor_y ),
	    Clear(ClearType::CurrentLine),
	    Print(format!("{}{}", buffer.pointer, buffer.prompt)),
	    cursor::MoveTo(
		buffer.cursor_x + buffer.pointer.len() as u16,
		buffer.cursor_y,
	    ),
	);

	let _ = stdout.flush();

	self.needs_redraw = false;
    }

    pub fn initialize(&self) {
	let mut stdout = stdout();
	enable_raw_mode().unwrap();
	let _ = queue!(stdout, EnterAlternateScreen);
	let _ = stdout.flush();
    }

    pub fn terminate(&self) {
	let mut stdout = stdout();
	disable_raw_mode().unwrap();
	let _ = queue!(stdout, LeaveAlternateScreen);
	let _ = stdout.flush();
    }
}
