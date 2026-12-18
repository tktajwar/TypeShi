use std::collections::VecDeque;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Write, stdout, Stdout, Error};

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

const CURSOR_START: u16 = 2;

pub struct TerminalScreen {
    pub width: usize,
    pub height: usize,
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub old_cursor_x: u16,
    pub old_cursor_y: u16,
    pub desired: VecDeque<ScreenLine>,
    pub rendered: VecDeque<ScreenLine>,
}

impl TerminalScreen {
    pub fn default() -> Self {
	let (width, height) = match size() {
	    Ok((width, height)) => (
		width as usize, height as usize
	    ),
	    _ => (32, 32),
	};

	Self {
	    width,
	    height,
	    cursor_x: 0,
	    cursor_y: 0,
	    old_cursor_x: 0,
	    old_cursor_y: 0,
	    desired: VecDeque::new(),
	    rendered: VecDeque::new(),
	}
    }

    pub fn draw(&mut self) {
	let mut changed = false;
	let mut stdout = stdout();

	for (y, line) in self.desired.iter().enumerate() {
	    if y >= self.height { break };

	    if let Some(rendered_line) = self.rendered.get(y)
		&& line == rendered_line { continue };

	    let y = y as u16;
	    let _ = queue!(
		stdout,
		cursor::MoveTo( 0, y ),
		Clear(CurrentLine),
	    );

	    let _ = line.print(&mut stdout);

	    changed = true;
	}

	if changed && self.desired.len() < self.height {
	    let _ = queue!(
		stdout,
		cursor::MoveTo( 0, self.desired.len() as u16 ),
		Clear(FromCursorDown),
	    );
	}

	if changed
	    || self.cursor_x != self.old_cursor_x
	    || self.cursor_y != self.old_cursor_y {
		let _ = self.sync_cursor(&mut stdout);
		changed = true;
	    }

	if changed {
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

	self.cursor_x = buffer.cursor_x as u16 + CURSOR_START;
	self.cursor_y = buffer.cursor_y as u16;

	for y in  (buffer.scroll + buffer.cursor_y) .. (buffer.scroll + self.height) {
	    if let Some(line) = buffer.line_at(y) {
		self.desired.push_back (
		    ScreenLine::from(line.to_owned())
		);
	    } else { break };
	}

	while self.desired.len() < self.height {
	    self.desired.push_back (
		ScreenLine::blank()
	    )
	}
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
    fn sync_cursor(&mut self, stdout: &mut Stdout) -> Result<(), Error> {
	self.old_cursor_x = self.cursor_x;
	self.old_cursor_y = self.cursor_y;

	queue!(
	    stdout,
	    cursor::MoveTo( self.cursor_x, self.cursor_y ),
	)
    }
}

#[derive(Clone)]
pub struct ScreenLine {
    hash: u64,
    line: Line,
}

impl ScreenLine {
    pub fn from_prompt(prompt: &str) -> Self {
	let line = Line::Prompt(
	    PromptLine { text: prompt.to_owned() }
	);
	Self {
	    hash: ScreenLine::hash_line(&line),
	    line,
	}
    }

    pub fn from_feedback(feedback: &str) -> Self {
	let line = Line::Feedback(
	    FeedbackLine { text: feedback.to_owned() }
	);
	Self {
	    hash: Self::hash_line(&line),
	    line,
	}
    }

    pub fn blank() -> Self {
	let line = Line::Blank;
	Self {
	    hash: Self::hash_line(&line),
	    line,
	}
    }

    fn hash_line(line: &Line) -> u64 {
	let mut hasher = DefaultHasher::new();
	line.hash(&mut hasher);
	hasher.finish()
    }

    pub fn print(&self, stdout: &mut Stdout) -> Result<(), Error> {
	match &self.line {
	    Line::Buffer(buffer) => {
		queue!(stdout, Print(&buffer.text))?
	    },
	    Line::Prompt(prompt) => {
		queue!(
		    stdout,
		    Print(">"),
		    cursor::MoveToColumn(CURSOR_START),
		    Print(&prompt.text),
		    Show,
		)?
	    },
	    Line::Feedback(feedback) => {
		queue!(
		    stdout,
		    Print("¡"),
		    cursor::MoveToColumn(CURSOR_START),
		    Print(&feedback.text),
		    Hide,
		)?
	    },
	    Line::Blank => {
		queue!(stdout, Print("~"))?
	    },
	}

	Ok(())
    }
}

impl From<String> for ScreenLine {
    fn from(text: String) -> Self {
	let line = Line::Buffer(
	    BufferLine { text }
	);
	Self {
	    hash: Self::hash_line(&line),
	    line,
	}
    }
}

impl PartialEq for ScreenLine {
    fn eq(&self, other: &Self) -> bool {
	self.hash == other.hash
    }
}

#[derive(Clone, Hash)]
pub enum Line {
    Buffer(BufferLine),
    Prompt(PromptLine),
    Feedback(FeedbackLine),
    Blank,
}

#[derive(Clone, Hash)]
pub struct BufferLine {
    text: String,
}

#[derive(Clone, Hash)]
pub struct PromptLine {
    text: String,
}

#[derive(Clone, Hash)]
pub struct FeedbackLine {
    text: String,
}
