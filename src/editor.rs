use std::error::Error;
use std::io::Write;
use std::io::stdout;

use crossterm::{cursor, queue};
use crossterm::terminal::size;
use crossterm::event::{
    read, Event, Event::Key, KeyCode::{self,Char}, KeyEvent, KeyModifiers
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType
};

mod buffer;

use buffer::FileBuffer;

pub struct Editor {
    screen_width: u16,
    screen_height: u16,
    cursor_x: u16,
    cursor_y: u16,
    buffer: FileBuffer,
}

impl Editor {
    pub fn default() -> Self {
	let (width, height) = match size() {
	    Ok((width, height)) => (width, height),
	    _ => (32, 32),
	};
	
	Self {
	    screen_width: width,
	    screen_height: height,
	    cursor_x: 0,
	    cursor_y: 0,
	    buffer: FileBuffer::default(),
	}
    }

    pub fn run(mut self) -> std::io::Result<()> {
	self.editor_initialize();
	let ret = self.editor_loop();
	self.editor_terminate();

	ret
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

		(KeyModifiers::CONTROL, Char('p')) |
		(KeyModifiers::NONE, KeyCode::Up) => self.previous_line(),

		(KeyModifiers::CONTROL, Char('n')) |
		(KeyModifiers::NONE, KeyCode::Down)=> self.next_line(),

		(KeyModifiers::CONTROL, Char('b')) |
		(KeyModifiers::NONE, KeyCode::Left)=> self.backward_char(),

		(KeyModifiers::CONTROL, Char('f')) |
		(KeyModifiers::NONE, KeyCode::Right)=> self.forward_char(),

		(KeyModifiers::ALT, Char('<')) => self.beginning_of_buffer(),
		(KeyModifiers::ALT, Char('>')) => self.end_of_buffer(),

		(KeyModifiers::NONE, Char(c)) |
		(KeyModifiers::SHIFT, Char(c)) => self.put_key(c),

		(_, _) => self.put_mod_key(modifiers, code),
	    }
	}

	Ok(())
    }

    #[inline]
    fn editor_initialize(&mut self) {
	enable_raw_mode().unwrap();
	self.clear_screen();
	self.render_buffer();
    }

    #[inline]
    fn editor_terminate(&self) {
	disable_raw_mode().unwrap();
	self.clear_screen();
    }

    pub fn load_file (
	&mut self,
	file_path: &str,
    ) -> Result<(), Box<dyn Error>> {
	self.buffer.load_file(file_path)
    }

    pub fn load_welcome_message(&mut self) {
	self.buffer.load_welcome_message();
    }

    fn render_buffer(&mut self) {
	let lines = self.buffer.lines();
	let mut stdout = stdout();
	for i in 0..self.screen_height {
	    let line = match lines.get(i as usize) {
		Some(line) => line,
		None => "~",
	    };
	    let _ = queue!(stdout,  cursor::MoveTo( 0, i as u16 ));
	    print!("{}", line);
	}
	let _ = stdout.flush();
	self.sync_cursor();
    }

    fn sync_cursor(&mut self) {
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
    }

    fn next_line(&mut self) {
	self.cursor_y = (self.cursor_y + 1).min(self.screen_height - 1);
	self.sync_cursor();
    }

    fn previous_line(&mut self) {
	self.cursor_y = self.cursor_y.saturating_sub(1);
	self.sync_cursor();
    }

    fn forward_char(&mut self) {
	self.cursor_x = (self.cursor_x + 1).min(self.screen_width - 1);
	self.sync_cursor();
    }

    fn backward_char(&mut self) {
	self.cursor_x = self.cursor_x.saturating_sub(1);
	self.sync_cursor();
    }

    fn beginning_of_buffer(&mut self) {
	self.cursor_y = 0;
	self.sync_cursor();
    }

    fn end_of_buffer(&mut self) {
	self.cursor_y = self.screen_height - 1;
	self.sync_cursor();
    }

    fn put_key(&mut self, code: char) {
	print!("{code}");
	self.forward_char();
    }

    fn put_mod_key(&mut self, modifiers: KeyModifiers, code: KeyCode) {
	print!("{modifiers}-{code}");
	self.next_line();
    }

    fn clear_screen(&self) {
	let mut stdout = stdout();
	let _ = execute!(stdout, Clear(ClearType::All));
    }
}
