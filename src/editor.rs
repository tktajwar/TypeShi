use std::io::stdout;
use std::io::Write;

use crossterm::{cursor, queue};
use crossterm::terminal::size;
use crossterm::event::{
    read, Event, Event::Key, KeyCode::{self,Char}, KeyEvent, KeyModifiers
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, Clear, ClearType
};

pub struct Editor {
    screen_width: u16,
    screen_height: u16,
    cursor_x: u16,
    cursor_y: u16,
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
	    cursor_x: 2,
	    cursor_y: 2,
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

	let mut stdout = stdout();
	let _ = queue!(stdout,  cursor::MoveTo(2, 2));
	for _ in 2..self.screen_width-2 {
	    print!("~");
	}
	self.next_line();
	let _ = stdout.flush();
    }

    #[inline]
    fn editor_terminate(&self) {
	disable_raw_mode().unwrap();
	self.clear_screen();
    }

    fn next_line(&mut self) {
	if self.cursor_y + 1 >= self.screen_height { return };
	self.cursor_y += 1;
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
    }

    fn previous_line(&mut self) {
	if self.cursor_y == 0 { return };
	self.cursor_y -= 1;
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
    }

    fn forward_char(&mut self) {
	if self.cursor_x + 1 >= self.screen_width { return };
	self.cursor_x += 1;
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
    }

    fn backward_char(&mut self) {
	if self.cursor_x == 0 { return };
	self.cursor_x -= 1;
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
    }

    fn beginning_of_buffer(&mut self) {
	self.cursor_y = 0;
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
    }

    fn end_of_buffer(&mut self) {
	self.cursor_y = self.screen_height - 1;
	let mut stdout = stdout();
	let _ = execute!(stdout,  cursor::MoveTo(
	    self.cursor_x, self.cursor_y
	));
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
