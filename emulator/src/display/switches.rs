use std::io;

use crossterm::{cursor, queue, style::{self, Color}};
use hal::pac::Switches;

fn display_one_switch(stdout: &mut io::Stdout, id: usize, state: bool) -> io::Result<()> {
    if state {
        queue!(
            stdout,
            cursor::SavePosition,
            style::SetForegroundColor(Color::White),
            style::SetBackgroundColor(Color::AnsiValue(250)),
            style::Print("   "),
            cursor::MoveLeft(3),
            cursor::MoveDown(1),
            style::SetBackgroundColor(Color::AnsiValue(237)),
            style::Print(" "),
            style::Print(id),
            style::Print(" "),
            cursor::MoveLeft(3),
            cursor::MoveDown(1),
            style::Print("   "),
            style::ResetColor,
            cursor::RestorePosition,
        )
    } else {
        queue!(
            stdout,
            cursor::SavePosition,
            style::SetForegroundColor(Color::White),
            style::SetBackgroundColor(Color::AnsiValue(237)),
            style::Print("   "),
            cursor::MoveLeft(3),
            cursor::MoveDown(1),
            style::Print(" "),
            style::Print(id),
            style::Print(" "),
            cursor::MoveLeft(3),
            cursor::MoveDown(1),
            style::SetBackgroundColor(Color::AnsiValue(240)),
            style::Print("   "),
            style::ResetColor,
            cursor::RestorePosition,
        )
    }
}

fn display_all_switches(stdout: &mut io::Stdout) -> io::Result<()> {
    let switches = Switches::take().unwrap().read();
    for i in (0..10).rev() {
        display_one_switch(stdout, i, switches.get(i))?;
        queue!(stdout, cursor::MoveRight(4))?;
    }

    Ok(())
}

pub fn display_switches(stdout: &mut io::Stdout) -> io::Result<()> {
    queue!(
        stdout,
        cursor::SavePosition,
        style::Print("Switches :"),
        cursor::MoveDown(2),
        cursor::MoveLeft(7)
    )?;
    display_all_switches(stdout)?;

    queue!(stdout, cursor::RestorePosition)
}
