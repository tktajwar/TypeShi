use TypeShi::editor::parser::lex;

use std::io::{stdin,BufRead};

fn main() {
    for line in stdin().lock().lines() {
	let line = line.expect("Failed to read line");
	match lex(&line) {
	    Ok(tokens) => println!("{:?}", tokens),
	    Err(e) => println!("Error: {e}"),
	};
    }
}
