use crossterm::{
    cursor::MoveTo,
    event::{read, Event, KeyCode, KeyboardEnhancementFlags, PushKeyboardEnhancementFlags},
    execute,
    terminal::{disable_raw_mode, enable_raw_mode, Clear, ClearType},
};
use std::io::{stdout, Result, Write};

mod editor;
use editor::Editor; // Import the struct

fn main() -> Result<()> {
    enable_raw_mode()?;
    execute!(
        stdout(),
        Clear(ClearType::All),
        PushKeyboardEnhancementFlags(KeyboardEnhancementFlags::DISAMBIGUATE_ESCAPE_CODES)
    )?;

    let mut editor = Editor::new();

    loop {
        redraw(&editor)?;

        if let Event::Key(event) = read()? {
            match event.code {
                KeyCode::Char('w') => break, // Exit
                KeyCode::Char(c) => editor.insert_char(c),
                KeyCode::Backspace => editor.delete(),
                KeyCode::Enter => editor.insert_newline(),
                KeyCode::Up => editor.move_up(),
                KeyCode::Down => editor.move_down(),
                KeyCode::Left => {
                    editor.move_left();
                }
                KeyCode::Right => {
                    editor.move_right();
                }
                _ => {}
            }
        }
    }

    disable_raw_mode()?;
    Ok(())
}

fn redraw(editor: &Editor) -> Result<()> {
    let mut out = stdout();
    execute!(out, Clear(ClearType::All))?;
    for (row, line) in editor.buffer.iter().enumerate() {
        execute!(out, MoveTo(0, row as u16))?;
        out.write_all(line.as_bytes())?;
    }
    execute!(out, MoveTo(editor.cursor.1 as u16, editor.cursor.0 as u16))?;
    out.flush()
}
