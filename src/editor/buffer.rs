use std::error::Error;
use std::fmt;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct FileBuffer {
    file: Vec<String>,
    pub prompt: String,
    pub feedback: Option<BufferFeedback>,
    pub pointer: String,
    pub cursor_x: u16,
    pub cursor_y: u16,
    pub scroll_x: usize,
    pub scroll_y: usize,
}

impl FileBuffer {
    pub fn default() -> Self {
	Self {
	    file: Vec::new(),
	    prompt: String::new(),
	    feedback: None,
	    pointer: "> ".to_string(),
	    cursor_x: 0,
	    cursor_y: 0,
	    scroll_x: 0,
	    scroll_y: 0,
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

    pub fn lines(&self, height: usize) -> impl Iterator<Item = &String> {
	self.file.iter().skip(self.scroll_y).take(height)
    }

    pub fn insert_to_prompt(&mut self, c: char) {
	if self.cursor_x as usize >= self.prompt.len() {
	    self.prompt.push(c);
	} else {
	    self.prompt.insert(self.cursor_x as usize, c);
	}
	self.cursor_x += c.len_utf8() as u16;
    }

    pub fn delete_char(&mut self) {
	if (self.cursor_x as usize) < self.prompt.len() {
	    self.prompt.remove(self.cursor_x as usize);
	} else {
	    self.feedback = Some(BufferFeedback::EndOfPrompt);
	}
    }

    pub fn delete_backward_char(&mut self) {
	if self.prompt.is_empty() || self.cursor_x == 0 {
	    self.feedback = Some(BufferFeedback::BeginningOfPrompt);
	    return
	};

	if (self.cursor_x as usize) <= self.prompt.len() {
	    self.prompt.remove(self.cursor_x as usize - 1);
	    self.cursor_x -= 1;
	}
    }

    pub fn next_line(&mut self, height: u16) {
	if self.scroll_y + self.cursor_y as usize >= self.file.len() {
	    if self.scroll_y + height as usize <= self.file.len() + 4 {
		self.scroll_y += 1;
		self.cursor_y -= 1;
	    } else {
		self.feedback = Some(BufferFeedback::EndOfBuffer);
	    }
	    return
	}
	self.cursor_y += 1;
	if self.cursor_y >= height {
	    self.scroll_y += (self.cursor_y - height) as usize + 1;
	    self.cursor_y = height - 1;
	}
    }

    pub fn previous_line(&mut self) {
	if self.cursor_y == 0 {
	    if self.scroll_y > 0 {
		self.scroll_y -= 1;
	    } else {
		self.feedback = Some(BufferFeedback::BeginningOfBuffer);
	    }
	    return
	}
	self.cursor_y -= 1;
    }

    pub fn forward_char(&mut self) {
	if self.cursor_x as usize + 1 >= self.prompt.len() {
	    self.feedback = Some(BufferFeedback::EndOfPrompt);
	    return
	}
	self.cursor_x += 1;
    }

    pub fn backward_char(&mut self) {
	if self.cursor_x == 0 {
	    self.feedback = Some(BufferFeedback::BeginningOfPrompt);
	    return
	}
	self.cursor_x -= 1;
    }

    pub fn beginning(&mut self) {
	self.cursor_y = 0;
	self.scroll_y = 0;
    }

    pub fn end(&mut self, height: u16) {
	if height >= self.file.len() as u16 {
	    self.cursor_y = self.file.len() as u16;
	    self.clear_feedback();
	} else {
	    self.scroll_y = self.file.len() - height as usize + 5;
	    self.cursor_y = height - 5;
	}
    }

    pub fn beginning_of_prompt(&mut self) {
	self.cursor_x = 0;
    }

    pub fn end_of_prompt(&mut self) {
	self.cursor_x = self.prompt.len() as u16;
    }

    pub fn clear_feedback(&mut self) {
	self.feedback = None;
    }
}

pub enum BufferFeedback {
    BeginningOfBuffer,
    EndOfBuffer,
    BeginningOfPrompt,
    EndOfPrompt,
}

impl fmt::Display for BufferFeedback {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
	let feedback = match self {
	    BufferFeedback::BeginningOfBuffer => "Beginning of buffer.",
	    BufferFeedback::EndOfBuffer => "End of buffer.",
	    BufferFeedback::BeginningOfPrompt => "Beginning of prompt.",
	    BufferFeedback::EndOfPrompt => "End of prompt.",
	};
	formatter.write_str(feedback)
    }
}
