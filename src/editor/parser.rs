macro_rules! match_subcommand {
    (
	$cmd:ident, $rest:ident : $command:literal => $result:expr
    ) => {
	match $rest {
	    [] => Ok($result),
	    _ => Err(ParseError::UnexpectedArgument (
		format!("Command {} takes no argument", $command)
	    )),
	}
    };

    (
	$cmd:ident, $rest:ident : $command:literal, N => $result:expr
    ) => {
	match $rest {
	    [ Number(n) ] => Ok($result(*n)),
	    _ => Err(ParseError::UnexpectedArgument (
		format!("Command {} takes a number", $command)
	    )),
	}
    };

    (
	$cmd:ident, $rest:ident : $command:literal, N, S => $result:expr
    ) => {
	match $rest {
	    [ Number(n), Quoted(s) ] => Ok($result(*n, s.to_string())),
	    _ => Err(ParseError::UnexpectedArgument (
		format!("Command {} takes a number and a string", $command)
	    )),
	}
    };

    (
	$cmd:ident, $rest:ident : $command:literal, S => $result:expr
    ) => {
	match $rest {
	    [ Quoted(s) ] => Ok($result(s.to_string())),
	    _ => Err(ParseError::UnexpectedArgument (
		format!("Command {} takes a string", $command)
	    )),
	}
    };
}

macro_rules! match_cmd {
    (
	$cmd:ident,
	$rest:ident,
	$(
	    $command:literal $(|$alt:literal)* $(,$subcommand:ident)*
		=> $result:expr,
	    $help:literal
	),+ $(,)?
    ) => {
	match $cmd {
	    $(
		$command $(|$alt)* => {
		    match_subcommand! (
			$cmd, $rest : $command $(,$subcommand)* => $result
		    )
		},
	    )*
		"help" | "h" => {
		    match $rest {
			[] => Ok(Self::Help (
			    "Run help followed by a command name".to_string()
			)),
			[Word(w)] => {
			    match w.as_str() {
				$(
				    $command $(|$alt)* => Ok(Self::Help (
					format!("{}", $help)
				    )),
				)*
				    "help" | "h" => Ok(Self::Help (
					"Shows you help message for a command"
					    .to_string()
				    )),
				    _ => Err(ParseError::CommandNotFound (
					format!("{}", w)
				    )),
			    }
			},
			[Word(_), _] => Err(ParseError::UnexpectedArgument (
			    "Command help only takes one argument"
				.to_string()
			)),
			_ => Err(ParseError::UnexpectedArgument (
			    "Command help must be followed by another command name"
				.to_string()
			)),
		    }
		},
	    _ => Err(ParseError::CommandNotFound(
		format!("{}", $cmd)
	    )),
	}
    }
}

#[derive(PartialEq)]
pub enum ParseResult {
    Quit,
    GoTo(i64),
    GoToBeginning,
    GoToEnd,
    InsertLine(String),
    InsertLineAt(i64, String),
    Help(String),
}

#[derive(PartialEq)]
pub enum ParseError {
    CommandNotFound(String),
    EmptyPrompt,
    SyntaxError(String),
    LexFailure(String),
    UnexpectedArgument(String),
    MissingArgument(String),
}

impl TryFrom<&String> for ParseResult {
    type Error = ParseError;

    fn try_from(prompt: &String) -> Result<Self, Self::Error> {
	use Token::*;

	if prompt.is_empty() {
	    return Err(ParseError::EmptyPrompt);
	}

	let tokens = match lex(prompt) {
	    Ok(tokens) => tokens,
	    Err(e) => return Err(ParseError::LexFailure(e)),
	};

	let cmd = match tokens.first() {
	    Some(Word(w)) => w.as_str(),
	    Some(Token::Number(_)) => {
		return Err(ParseError::SyntaxError(
		    "Command cannot start with a number".to_string()
		))
	    },
	    Some(Token::Quoted(_)) => {
		return Err(ParseError::SyntaxError(
		    "Command cannot start with a quoted string".to_string()
		))
	    },
	    Some(Token::Shell(_))  => {
		return Err(ParseError::SyntaxError(
		    "Command cannot start with a shell call".to_string()
		))
	    },
	    None => return Err(ParseError::EmptyPrompt),
	};

	let rest = &tokens[1..];

	match_cmd! (
	    cmd,
	    rest,
	    "quit" | "q" => Self::Quit, "Quit the editor",
	    "go-to-line" | "gg", N =>
		Self::GoTo, "Goes to line number",
	    "beginning-of-buffer" | "beg" =>
		Self::GoToBeginning, "Goes to beginning of buffer",
	    "end-of-buffer" | "end" =>
		Self::GoToEnd, "Goes to end of buffer",
	    "insert-line" | "i", S =>
		Self::InsertLine, "Insert a new line below the curosr",
	    "insert-line-at" | "ia", N, S =>
		Self::InsertLineAt, "Insert a new line at given line number",
	)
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
