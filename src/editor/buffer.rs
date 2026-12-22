use std::cmp::min;
use std::error::Error;
use std::fmt;

const VERSION: &str = env!("CARGO_PKG_VERSION");

pub struct FileBuffer {
    file: Vec<String>,
    pub prompt: String,
    pub feedback: Option<BufferFeedback>,
    pub cursor_x: usize,
    pub cursor_y: usize,
    pub scroll: usize,
}

impl FileBuffer {
    pub fn default() -> Self {
	Self {
	    file: Vec::new(),
	    prompt: String::new(),
	    feedback: None,
	    cursor_x: 0,
	    cursor_y: 0,
	    scroll: 0,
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

    pub fn line_at(&self, y: usize) -> Option<&String> {
	self.file.get(y)
    }

    pub fn lines(&self, height: usize) -> impl Iterator<Item = &String> {
	let start = self.scroll;
	let end = min(start + height, self.file.len());

	if let Some(lines) = self.file.get(start..end) {
	    lines.iter()
	} else {
	    [].iter()
	}
    }

    pub fn insert_to_prompt(&mut self, c: char) {
	if self.cursor_x >= self.prompt.len() {
	    self.prompt.push(c);
	} else {
	    self.prompt.insert(self.cursor_x, c);
	}
	self.cursor_x += c.len_utf8();
    }

    pub fn delete_char(&mut self) {
	if (self.cursor_x) < self.prompt.len() {
	    self.prompt.remove(self.cursor_x);
	} else {
	    self.feedback = Some(BufferFeedback::EndOfPrompt);
	}
    }

    pub fn delete_backward_char(&mut self) {
	if self.prompt.is_empty() || self.cursor_x == 0 {
	    self.feedback = Some(BufferFeedback::BeginningOfPrompt);
	    return
	};

	if (self.cursor_x) <= self.prompt.len() {
	    self.prompt.remove(self.cursor_x - 1);
	    self.cursor_x -= 1;
	}
    }

    pub fn next_line(&mut self, height: usize) {
	if self.scroll + self.cursor_y >= self.file.len() {
	    if self.scroll + height <= self.file.len() + 4 {
		self.scroll += 1;
		self.cursor_y -= 1;
	    } else {
		self.feedback = Some(BufferFeedback::EndOfBuffer);
	    }
	    return
	}
	self.cursor_y += 1;
	if self.cursor_y >= height {
	    self.scroll += (self.cursor_y - height) + 1;
	    self.cursor_y = height - 1;
	}
    }

    pub fn previous_line(&mut self) {
	if self.cursor_y == 0 {
	    if self.scroll > 0 {
		self.scroll -= 1;
	    } else {
		self.feedback = Some(BufferFeedback::BeginningOfBuffer);
	    }
	    return
	}
	self.cursor_y -= 1;
    }

    pub fn forward_char(&mut self) {
	if self.cursor_x + 1 > self.prompt.len() {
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
	self.scroll = 0;
    }

    pub fn end(&mut self, height: usize) {
	if height >= self.file.len() {
	    self.cursor_y = self.file.len();
	    self.clear_feedback();
	} else {
	    self.scroll = self.file.len() - height + 5;
	    self.cursor_y = height - 5;
	}
    }

    pub fn go_to_line(&mut self, line: usize, height: usize) {
	if line > self.file.len() {
	    self.feedback = Some(BufferFeedback::LineDoesNotExist(line));
	    return
	}
	if line < height {
	    self.cursor_y = line;
	    self.scroll = 0;
	} else {
	    self.scroll = line.saturating_sub(self.cursor_y);
	}
    }

    pub fn beginning_of_prompt(&mut self) {
	self.cursor_x = 0;
    }

    pub fn end_of_prompt(&mut self) {
	self.cursor_x = self.prompt.len();
    }

    fn clear_feedback(&mut self) {
	self.feedback = None;
    }

    pub fn clear_prompt(&mut self) {
	self.prompt.clear();
	self.end_of_prompt();
    }

    pub fn insert_at_line (
	&mut self,
	line_number: usize,
	line: String,
    ) {
	if line_number > self.file.len() {
	    self.feedback = Some(
		BufferFeedback::LineDoesNotExist(line_number)
	    );
	    return
	}

	self.file.insert(line_number, line);
    }

    pub fn insert_line_at_cursor (
	&mut self,
	line: String,
    ) {
	self.insert_at_line(self.cursor_y, line);
    }

    pub fn delete_at_line (&mut self, line_number: usize) {
	if line_number > self.file.len() {
	    self.feedback = Some(
		BufferFeedback::LineDoesNotExist(line_number)
	    );
	    return
	}

	self.file.remove(self.cursor_y);
    }

    pub fn delete_line_at_cursor (&mut self) {
	self.delete_at_line(self.cursor_y);
    }
}

pub enum BufferFeedback {
    BeginningOfBuffer,
    EndOfBuffer,
    BeginningOfPrompt,
    EndOfPrompt,
    CommandHelp(String),
    CommandNotFound(String),
    EmptyPrompt,
    SyntaxError(String),
    LexFailure(String),
    UnexpectedArgument(String),
    MissingArgument(String),
    LineDoesNotExist(usize),
}

impl fmt::Display for BufferFeedback {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
	let feedback = match self {
	    BufferFeedback::BeginningOfBuffer => "Beginning of buffer.",
	    BufferFeedback::EndOfBuffer => "End of buffer.",
	    BufferFeedback::BeginningOfPrompt => "Beginning of prompt.",
	    BufferFeedback::EndOfPrompt => "End of prompt.",
	    BufferFeedback::CommandNotFound(s) => &format!(
		"Command not found: {s}"
	    ),
	    BufferFeedback::CommandHelp(s) => &format!("Help: {s}"),
	    BufferFeedback::EmptyPrompt => "Prompt is empty.",
	    BufferFeedback::SyntaxError(s) => &format!("Syntax error: {s}"),
	    BufferFeedback::LexFailure(s) => &format!("Lex failure: {s}"),
	    BufferFeedback::UnexpectedArgument(s) => {
		&format!("Unexpected Argument: {s}")
	    },
	    BufferFeedback::MissingArgument(s) => {
		&format!("Missing Argument: {s}")
	    },
	    BufferFeedback::LineDoesNotExist(line) => {
		&format!("Line {line} does not exist")
	    },
	};
	formatter.write_str(feedback)
    }
}
