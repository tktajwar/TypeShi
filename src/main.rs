mod editor;

fn main() -> std::io::Result<()> {
    let editor = editor::Editor::default();
    editor.run()
}
