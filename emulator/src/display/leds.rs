use std::io;

use crossterm::{cursor, queue, style::{self, Color}};
use hal::pac::Leds;

fn display_one_led(stdout: &mut io::Stdout, id: usize, state: bool) -> io::Result<()> {
    let color = if state {Color::AnsiValue(1)} else {Color::AnsiValue(237)};
    queue!(
        stdout,
        cursor::SavePosition,
        style::SetForegroundColor(Color::White),
        style::SetBackgroundColor(color),
        style::Print("   "),
        cursor::MoveLeft(3),
        cursor::MoveDown(1),
        style::Print(" "),
        style::Print(id),
        style::Print(" "),
        cursor::MoveLeft(3),
        cursor::MoveDown(1),
        style::Print("   "),
        style::ResetColor,
        cursor::RestorePosition,
    )
}

fn display_all_leds(stdout: &mut io::Stdout) -> io::Result<()> {
    let leds = Leds::take().unwrap().read();
    for i in (0..10).rev() {
        display_one_led(stdout, i, leds.get(i))?;
        queue!(stdout, cursor::MoveRight(4))?;
    }

    Ok(())
}

pub fn display_leds(stdout: &mut io::Stdout) -> io::Result<()> {
    queue!(
        stdout,
        cursor::SavePosition,
        style::Print("Leds :"),
        cursor::MoveDown(2),
        cursor::MoveLeft(3)
    )?;
    display_all_leds(stdout)?;

    queue!(stdout, cursor::RestorePosition)
}
