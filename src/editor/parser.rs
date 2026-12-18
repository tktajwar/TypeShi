#[derive(PartialEq)]
pub enum ParseResult {
    Quit,
    CommandNotFound,
    EmptyPrompt,
}

impl From<&String> for ParseResult {
    fn from(prompt: &String) -> Self {
	match prompt.split(" ").next() {
	    Some("quit") => Self::Quit,
	    Some(s) => {
		if s.is_empty() {
		    Self::EmptyPrompt
		} else {
		    Self::CommandNotFound
		}
	    },
	    None => {
		Self::EmptyPrompt
	    },
	}
    }
}
