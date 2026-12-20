use TypeShi::editor;

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let mut editor = editor::Editor::default();
    if let Some(file_path) = args.get(1) {
	if let Err(e) = editor.load_file(file_path) {
	    eprintln!("Error reading file: {}", e);
	}
    } else {
	editor.load_welcome_message();
    }

    editor.run()
}
