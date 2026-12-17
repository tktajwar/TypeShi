use std::fmt;
use std::io::{Write, stdout, Stdout, Error};
use std::collections::VecDeque;

use crossterm::{cursor, queue};
use crossterm::cursor::{Hide,Show};
use crossterm::style::Print;
use crossterm::terminal::size;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear,
    EnterAlternateScreen, LeaveAlternateScreen,
};
use crossterm::terminal::ClearType::{
    CurrentLine,
    FromCursorDown,
};

use super::buffer::FileBuffer;

const WIDTH_START: u16 = 2;

pub struct TerminalScreen {
    pub width: usize,
    pub height: usize,
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub desired: VecDeque<ScreenLine>,
    pub rendered: VecDeque<ScreenLine>,
}

impl TerminalScreen {
    pub fn default() -> Self {
	let (width, height) = match size() {
	    Ok((width, height)) => (
		(width - WIDTH_START) as usize, height as usize
	    ),
	    _ => (32, 32),
	};

	Self {
	    width,
	    height,
	    cursor_x: 0,
	    cursor_y: 0,
	    desired: VecDeque::new(),
	    rendered: VecDeque::new(),
	}
    }

    pub fn draw(&mut self) {
	let mut changed = false;
	let mut stdout = stdout();

	for (y, line) in self.desired.iter().enumerate() {
	    if y >= self.height { break };

	    if let Some(rendered_line) = self.rendered.get(y) {
		if line == rendered_line { continue };
	    }

	    let y = y as u16;
	    let _ = queue!(
		stdout,
		cursor::MoveTo( 0, y ),
		Clear(CurrentLine),
		Print(&line.status),
	    );

	    if !line.text.is_empty() {
		let _ = queue!(
		    stdout,
		    cursor::MoveTo( 2, y ),
		    Print(&line.text),
		);
	    }

	    changed = true;
	}

	if changed && self.desired.len() < self.height {
	    let _ = queue!(
		stdout,
		cursor::MoveTo( 0, self.desired.len() as u16 ),
		Clear(FromCursorDown),
	    );
	}

	if changed {
	    let _ = self.sync_cursor(&mut stdout);
	    let _ = stdout.flush();
	}

	self.rendered = self.desired.clone();
    }

    pub fn capture_buffer(&mut self, buffer: &FileBuffer) {
	self.desired.clear();

	for y in buffer.scroll .. buffer.scroll + buffer.cursor_y {
	    if let Some(line) = buffer.line_at(y) {
		self.desired.push_back (
		    ScreenLine::from(line.to_owned())
		);
	    } else { break };
	}

	if let Some(feedback) = &buffer.feedback {
	    self.desired.push_back (
		ScreenLine::from_feedback(&format!("{feedback}"))
	    );
	} else {
	    self.desired.push_back (
		ScreenLine::from_prompt(&buffer.prompt)
	    );
	}

	self.cursor_x = buffer.cursor_x as u16 + WIDTH_START;
	self.cursor_y = buffer.cursor_y as u16;

	for y in  (buffer.scroll + buffer.cursor_y) .. (buffer.scroll + self.height) {
	    if let Some(line) = buffer.line_at(y) {
		self.desired.push_back (
		    ScreenLine::from(line.to_owned())
		);
	    } else { break };
	}

	// while self.desired.len() < self.height {
	//     self.desired.push_back (
	// 	ScreenLine::blank()
	//     )
	// }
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
	let _ = queue!(stdout, Show, LeaveAlternateScreen);
	let _ = stdout.flush();
    }

    #[inline]
    fn sync_cursor(&self, stdout: &mut Stdout) -> Result<(), Error> {
	queue!(
	    stdout,
	    cursor::MoveTo( self.cursor_x, self.cursor_y ),
	)
    }
}

#[derive(Clone, PartialEq)]
pub struct ScreenLine {
    status: LineStatus,
    text: String,
}

impl ScreenLine {
    pub fn from_prompt(prompt: &str) -> Self {
	Self {
	    status: LineStatus::Prompt,
	    text: prompt.to_string(),
	}
    }

    pub fn from_feedback(feedback: &str) -> Self {
	Self {
	    status: LineStatus::Feedback,
	    text: feedback.to_string(),
	}
    }

    pub fn blank() -> Self {
	Self {
	    status: LineStatus::Blank,
	    text: "".to_string(),
	}
    }
}

impl From<String> for ScreenLine {
    fn from(text: String) -> Self {
	ScreenLine {
	    status: LineStatus::Saved,
	    text,
	}
    }
}

#[derive(Clone, PartialEq)]
pub enum LineStatus {
    Blank,
    Saved,
    Unsaved,
    Prompt,
    Feedback,
    Extension,
}

impl fmt::Display for LineStatus {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
	let status = match self {
	    Self::Blank => "~",
	    Self::Saved | Self::Extension => " ",
	    Self::Unsaved => "u",
	    Self::Prompt => ">",
	    Self::Feedback => "¡",
	};
	formatter.write_str(status)
    }
}
