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
enum Token {
    Word(String),
    Number(i64),
    Quoted(String),
    Shell(String),
}

fn lex(prompt: &str) -> Result<Vec<Token>, String> {
    let mut chars = prompt.chars().peekable();
    let mut tokens = Vec::new();

    while let Some(&ch) = chars.peek() {
	match ch {
	    '\"' => {
		chars.next();
		let mut text = String::new();
		loop {
		    match chars.next() {
			Some('\"') => break,
			Some('\\') => {
			    match chars.next() {
				Some('\"') => text.push('\"'),
				Some('\\') => text.push('\\'),
				Some('n') => text.push('\n'),
				Some('t') => text.push('\t'),
				Some(c) => return Err(format!(
				    "Unsupported escape sequence: \\{c}"
				)),
				None => return Err(
				    "Unfinished escape sequence".to_string()
				),
			    }
			},
			Some(c) => text.push(c),
			None => return Err(
			    "Unfinished quoted string".to_string()
			),
		    }
		};
		tokens.push(Token::Quoted(text))
	    },
	    '$' => {
		chars.next();
		if chars.peek().is_none() {
		    return Err(
			"Lonely '$'".to_string()
		    )
		}
		if let Some(c) = chars.next() &&
		    c != '\"' {
			return Err(format!(
			    "Invalid syntax at ${c}"
			))
		    }
		let mut shell = String::new();
		loop {
		    match chars.next() {
			Some('\"') => break,
			Some('\\') => {
			    match chars.next() {
				Some('\"') => shell.push('\"'),
				Some('\\') => shell.push('\\'),
				Some('n') => shell.push('\n'),
				Some('t') => shell.push('\t'),
				Some(c) => return Err(format!(
				    "Unsupported escape sequence: \\{c}"
				)),
				None => return Err(
				    "Unfinished escape sequence".to_string()
				),
			    }
			},
			Some(c) => shell.push(c),
			None => return Err(
			    "Unfinished shell string".to_string()
			),
		    }
		}
		tokens.push(Token::Shell(shell));
	    },
	    '0'..='9' | '-' => {
		let mut num = String::new();
		num.push(chars.next().unwrap());
		loop {
		    match chars.next() {
			Some(c) if c.is_whitespace() => break,
			None => break,
			Some(d) if d.is_ascii_digit() => num.push(d),
			_ => return Err(
			    "Invalid number syntax".to_string()
			),
		    }
		}
		if num == "-" {
		    return Err(
			    "Invalid number syntax".to_string()
		    )
		}
		tokens.push(Token::Number(num.parse().unwrap()));
	    },
	    c if c.is_whitespace() => {chars.next();},
	    _ => {
		let mut word = String::new();
		loop {
		    match chars.next() {
			Some(c) if c.is_whitespace() => break,
			None => break,
			Some(c) => word.push(c),
		    }
		}
		tokens.push(Token::Word(word));
	    },
	}
    }

    Ok(tokens)
}
