use std::io;

use crossterm::{cursor, queue, style::{self, Color}};
use hal::pac::{DigitState, Display};

fn display_hsegment(stdout: &mut io::Stdout, state: bool) -> io::Result<()> {
    let bright_color = if !state {Color::AnsiValue(1)} else {Color::AnsiValue(237)};
    queue!(
        stdout,
        style::SetBackgroundColor(bright_color),
        //style::Print("       "),
        //cursor::MoveLeft(1),
        cursor::MoveRight(1),
        style::Print("     "),
    )
}

fn display_vsegment(stdout: &mut io::Stdout, state: bool) -> io::Result<()> {
    let bright_color = if !state {Color::AnsiValue(1)} else {Color::AnsiValue(237)};
    queue!(
        stdout,
        style::SetBackgroundColor(bright_color),
        //style::Print(" "),
        cursor::MoveDown(1),
        //cursor::MoveLeft(1),
        style::Print(" "),
        cursor::MoveDown(1),
        cursor::MoveLeft(1),
        style::Print(" "),
        cursor::MoveDown(1),
        cursor::MoveLeft(1),
        //style::Print(" "),
        //cursor::MoveLeft(1),
    )
}

fn display_one_digit(stdout: &mut io::Stdout, digit: DigitState) -> io::Result<()> {
    queue!(stdout, cursor::SavePosition)?;

    display_hsegment(stdout, digit.get(0))?;
    display_vsegment(stdout, digit.get(1))?;
    display_vsegment(stdout, digit.get(2))?;
    queue!(
        stdout,
        cursor::RestorePosition,
        cursor::SavePosition
    )?;
    display_vsegment(stdout, digit.get(5))?;
    display_vsegment(stdout, digit.get(4))?;
    display_hsegment(stdout, digit.get(3))?;
    queue!(
        stdout,
        cursor::MoveLeft(6),
        cursor::MoveUp(3)
    )?;
    display_hsegment(stdout, digit.get(6))?;

    queue!(stdout, cursor::RestorePosition)
}

fn display_all_digits(stdout: &mut io::Stdout) -> io::Result<()> {
    let display = Display::take().unwrap();
    for i in (0..6).rev() {
        display_one_digit(stdout, display.read(i))?;
        queue!(stdout, cursor::MoveRight(9))?;
    }

    Ok(())
}

pub fn display_digits(stdout: &mut io::Stdout) -> io::Result<()> {
    queue!(
        stdout,
        cursor::SavePosition,
        style::Print("7-segments digits :"),
        cursor::MoveDown(2),
        cursor::MoveLeft(16)
    )?;
    display_all_digits(stdout)?;

    queue!(stdout, cursor::RestorePosition)
}
