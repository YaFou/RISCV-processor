use std::io;

use crossterm::{cursor, queue, style::{self, Color}};
use hal::pac::Buttons;

fn display_one_button(stdout: &mut io::Stdout, id: usize, state: bool) -> io::Result<()> {
    let color = if state {Color::AnsiValue(250)} else {Color::AnsiValue(237)};
    queue!(
        stdout,
        cursor::SavePosition,
        style::SetForegroundColor(Color::Black),
        style::SetBackgroundColor(color),
        style::Print("      "),
        cursor::MoveLeft(6),
        cursor::MoveDown(1),
        style::Print("   "),
        style::Print(id),
        style::Print("  "),
        cursor::MoveLeft(6),
        cursor::MoveDown(1),
        style::Print("      "),
        style::ResetColor,
        cursor::RestorePosition,
    )
}

fn display_all_buttons(stdout: &mut io::Stdout) -> io::Result<()> {
    let buttons = Buttons::take().unwrap();
    for i in (0..4).rev() {
        display_one_button(stdout, i, buttons.read(i))?;
        queue!(stdout, cursor::MoveRight(7))?;
    }

    Ok(())
}

pub fn display_buttons(stdout: &mut io::Stdout) -> io::Result<()> {
    queue!(
        stdout,
        cursor::SavePosition,
        style::Print("Buttons :"),
        cursor::MoveDown(2),
        cursor::MoveLeft(6)
    )?;
    display_all_buttons(stdout)?;

    queue!(stdout, cursor::RestorePosition)
}
