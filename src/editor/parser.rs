#[derive(PartialEq)]
pub enum ParseResult {
    CommandNotFound(String),
    EmptyPrompt,
    SyntaxError(String),
    LexFailure(String),
    UnexpectedArgument(String),
    MissingArgument(String),
    Quit,
    GoTo(usize),
    GoToBeginning,
    GoToEnd,
    InsertLine(String),
    InsertLineAt(usize, String),
}

impl From<&String> for ParseResult {
    fn from(prompt: &String) -> Self {
	use Token::*;

	if prompt.is_empty() {
	    return Self::EmptyPrompt;
	}

	let tokens = match lex(prompt) {
	    Ok(tokens) => tokens,
	    Err(e) => return Self::LexFailure(e),
	};

	match &tokens[..] {
	    [Word(c)] if *c == "quit" => Self::Quit,
	    [Word(c), ..] if *c == "quit" => Self::UnexpectedArgument (
		"Quit takes no argument".to_string()
	    ),

	    [Word(c), Word(u), Word(p), Number(n)] if *c == "go"
		&& *u == "to" => {
		if *p != "line" {
		    return Self::UnexpectedArgument (
			"Invlid go-to unit (use 'line')".to_string()
		    )
		}
		if *n < 0 {
		    return Self::UnexpectedArgument (
			"Line number cannot be negative".to_string()
		    )
		}
		Self::GoTo(*n as usize)
	    },
	    [Word(c), Word(u), Word(d)] if *c == "go"
		&& *u == "to" => {
		    match d.as_str() {
			"beginning" | "beg" => Self::GoToBeginning,
			"end" => Self::GoToEnd,
			_ => Self::UnexpectedArgument (
			    "Invalid go-to argument".to_string()
			),
		    }
		},
	    [Word(c)] if *c == "go" => Self::MissingArgument (
		"Go-to requires an unit and a number".to_string()
	    ),
	    [Word(c), Word(u)] if *c == "go"
		&& *u == "to" => Self::MissingArgument (
		    "Go-to requires an unit and a number".to_string()
		),
	    [Word(c), ..] if *c == "go" => Self::UnexpectedArgument (
		"Invalid go-to argument".to_string()
	    ),

	    [Word(c), Quoted(line)] if *c == "insert" => Self::InsertLine (
		line.to_string()
	    ),
	    [Word(c), Word(at), Number(line_number), Quoted(line)]
		if *c == "insert"
		&& *at == "at"  => Self::InsertLineAt (
		    *line_number as usize,
		    line.to_string(),
		),
	    [Word(c)] if *c == "insert" => Self::MissingArgument (
		"Insert expects a line".to_string()
	    ),
	    [Word(c), ..] if *c == "insert" => Self::UnexpectedArgument (
		"Invalid insert argument".to_string()
	    ),

	    [Word(c)] | [Word(c), ..] => {Self::CommandNotFound(c.to_string())},
	    [] => {Self::EmptyPrompt},
	    [Number(_), ..] => {Self::SyntaxError(
		"Command cannot start with a number".to_string()
	    )},
	    [Quoted(_), ..] => {Self::SyntaxError(
		"Command cannot start with a quoted string".to_string()
	    )},
	    [Shell(_), ..] => {Self::SyntaxError(
		"Command cannot start with a shell string".to_string()
	    )},
	}
    }
}

#[derive(Debug)]
pub enum Token {
    Word(String),
    Number(i64),
    Quoted(String),
    Shell(String),
}

pub fn lex(prompt: &str) -> Result<Vec<Token>, String> {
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
