pub struct FileBuffer {
    file: Vec<String>,
}

impl FileBuffer {
    pub fn default() -> Self {
	Self {
	    file: Vec::new(),
	}
    }

    pub fn push_line(&mut self, line: &str) {
	self.file.push(line.to_string());
    }

    pub fn lines(&self) -> &Vec<String> {
	&self.file
    }
}
