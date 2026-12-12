use std::error::Error;

pub struct FileBuffer {
    file: Vec<String>,
}

impl FileBuffer {
    pub fn default() -> Self {
	Self {
	    file: Vec::new(),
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
	self.push_line("You did not open any file. ");
	self.push_line("This is supposed to be a line editor. ");
	self.push_line("Currently under development.");
    }

    #[inline]
    fn push_line(&mut self, line: &str) {
	self.file.push(line.to_string());
    }

    pub fn lines(&self) -> &Vec<String> {
	&self.file
    }
}
