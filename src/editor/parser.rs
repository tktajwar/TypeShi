use super::buffer::{BufferFeedback, FileBuffer};

pub fn parse_command(buffer: &mut FileBuffer) {
    match buffer.prompt.split(" ").next() {
	Some(s) => {
	    if s.is_empty() {
		buffer.feedback = Some(BufferFeedback::EmptyPrompt)
	    } else {
		buffer.feedback = Some(BufferFeedback::CommandNotFound)
	    }
	},
	None => {
	    buffer.feedback = Some(BufferFeedback::EmptyPrompt)
	},
    };

    buffer.clear_prompt();
}
