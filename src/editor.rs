use std::error::Error;

use crossterm::event::{
    read, Event::Key, KeyCode::{self,Char}, KeyEvent, KeyModifiers
};

pub mod buffer;
pub mod parser;
pub mod screen;

use buffer::{BufferFeedback, FileBuffer};
use parser::{ParseResult, ParseError};
use screen::TerminalScreen;

pub struct Editor {
    screen: TerminalScreen,
    buffer: FileBuffer,
}

impl Editor {
    pub fn default() -> Self {
	Self {
	    screen: TerminalScreen::default(),
	    buffer: FileBuffer::default(),
	}
    }

    pub fn run(mut self) -> std::io::Result<()> {
	self.editor_initialize();
	self.editor_loop()?;

	Ok(())
    }

    #[inline]
    fn editor_loop(&mut self) -> std::io::Result<()> {
	loop {
	    let event = read()?;

	    let Key(KeyEvent {
		code, modifiers, ..
	    }) = event else { continue };

	    match (modifiers, code) {
		(KeyModifiers::CONTROL, Char('q')) => break,

		(KeyModifiers::CONTROL, Char('m')) |
		(KeyModifiers::NONE, KeyCode::Enter) => {
		    let res = ParseResult::try_from(&self.buffer.prompt);
		    self.buffer.clear_prompt();
		    if res == Ok(ParseResult::Quit) { break; }
		    self.run_command(res);
		},

		(KeyModifiers::CONTROL, Char('p')) |
		(KeyModifiers::NONE, KeyCode::Up) => self.buffer.previous_line(),

		(KeyModifiers::CONTROL, Char('n')) |
		(KeyModifiers::NONE, KeyCode::Down)=> self.buffer.next_line(
		    self.screen.buffer_height
		),

		(KeyModifiers::CONTROL, Char('b')) |
		(KeyModifiers::NONE, KeyCode::Left)=> self.buffer.backward_char(),

		(KeyModifiers::CONTROL, Char('f')) |
		(KeyModifiers::NONE, KeyCode::Right)=> self.buffer.forward_char(),

		(KeyModifiers::ALT, Char('<')) => self.buffer.beginning(),
		(KeyModifiers::ALT, Char('>')) => self.buffer.end(
		    self.screen.buffer_height
		),

		(KeyModifiers::CONTROL, Char('a')) => {
		    self.buffer.beginning_of_prompt()
		},
		(KeyModifiers::CONTROL, Char('e')) => {
		    self.buffer.end_of_prompt()
		},

		(KeyModifiers::CONTROL, Char('d')) => {
		    self.buffer.delete_char()
		},
		(KeyModifiers::NONE, KeyCode::Backspace) => {
		    self.buffer.delete_backward_char()
		},

		(KeyModifiers::NONE, Char(c)) |
		(KeyModifiers::SHIFT, Char(c)) => {
		    self.buffer.insert_to_prompt(c)
		},

		(_, _) => {},
	    }

	    self.screen.capture_buffer(&self.buffer);
	    self.screen.draw();
	    self.buffer.feedback = None;
	}

	Ok(())
    }

    #[inline]
    fn editor_initialize(&mut self) {
	self.screen.initialize();
	self.screen.capture_buffer(&self.buffer);
	self.screen.draw();
    }

    pub fn load_file (
	&mut self,
	file_path: &str,
    ) -> Result<(), Box<dyn Error>> {
	self.buffer.load_file(file_path)?;
	Ok(())
    }

    pub fn load_welcome_message(&mut self) {
	self.buffer.load_welcome_message();
    }

    fn run_command(
	&mut self,
	parse_result: Result<ParseResult, ParseError>,
    ) {
	use ParseResult::*;
	use ParseError::*;

	if let Err(e) = parse_result {
	    self.buffer.feedback = Some ( match e {
		CommandNotFound(s) => BufferFeedback::CommandNotFound(s),
		EmptyPrompt => BufferFeedback::EmptyPrompt,
		SyntaxError(s) => BufferFeedback::SyntaxError(s),
		LexFailure(s) => BufferFeedback::LexFailure(s),
		UnexpectedArgument(s) => BufferFeedback::UnexpectedArgument(s),
		MissingArgument(s) => BufferFeedback::MissingArgument(s),
	    } );
	} else if let Ok(result) = parse_result {
	    match result {
		Quit => (),
		Help(s) => {
		    self.buffer.feedback = Some (
			BufferFeedback::CommandHelp(s)
		    )
		},
		GoTo(n) => {
		    self.buffer.go_to_line(n as usize, self.screen.buffer_height);
		},
		GoToBeginning => {
		    self.buffer.beginning();
		},
		GoToEnd => {
		    self.buffer.end(self.screen.buffer_height);
		},
		InsertLine(line) => {
		    self.buffer.insert_line_at_cursor(line);
		},
		InsertLineAt(line_number, line) => {
		    self.buffer.insert_at_line(line_number as usize, line);
		},
	    };
	}
    }
}

impl Drop for Editor {
    fn drop(&mut self) {
	self.screen.terminate();
    }
}
