use std::error::Error;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct FileBuffer {
    file: Vec<String>,
    pub cursor_x: u16,
    pub cursor_y: u16,
}

impl FileBuffer {
    pub fn default() -> Self {
	Self {
	    file: Vec::new(),
	    cursor_x: 2,
	    cursor_y: 0,
	}
    }

    pub fn load_file (
	&mut self,
	file_path: &str,
    ) -> Result<(), Box<dyn Error>> {
	let file_content = std::fs::read_to_string(file_path)?;
	self.file.clear();
	for line in file_content.lines() {
	    self.push_line(line)
	}

	Ok(())
    }

    pub fn load_welcome_message(&mut self) {
	self.file.clear();
	self.push_line("Welcome to TypeShi Text Editor");
	self.push_line(&format!("version {}", VERSION));
	self.push_line("You did not open any file. ");
	self.push_line("This is supposed to be a line editor. ");
	self.push_line("Currently under development.");
    }

    #[inline]
    fn push_line(&mut self, line: &str) {
	self.file.push(line.to_string());
    }

    pub fn lines(&self) -> impl Iterator<Item = &String> {
	self.file.iter()
    }

    pub fn next_line(&mut self) {
	self.cursor_y = (self.cursor_y + 1).min(self.file.len() as u16);
    }

    pub fn previous_line(&mut self) {
	self.cursor_y = self.cursor_y.saturating_sub(1);
    }

    pub fn forward_char(&mut self) {
	self.cursor_x += 1;
    }

    pub fn backward_char(&mut self) {
	self.cursor_x = self.cursor_x.saturating_sub(1);
    }

    pub fn beginning(&mut self) {
	self.cursor_y = 0;
    }

    pub fn end(&mut self) {
	self.cursor_y = self.file.len() as u16;
    }
}
