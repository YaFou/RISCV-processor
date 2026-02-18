use std::io;

use crossterm::{cursor, queue};

mod buttons;
mod digits;
mod leds;
mod switches;

pub fn display_peripherals(stdout: &mut io::Stdout) -> io::Result<()> {
    queue!(
        stdout,
        cursor::MoveTo(1,1)
    )?;
    digits::display_digits(stdout)?;
    queue!(
        stdout,
        cursor::MoveTo(1,11)
    )?;
    leds::display_leds(stdout)?;
    queue!(
        stdout,
        cursor::MoveTo(1,17)
    )?;
    switches::display_switches(stdout)?;
    queue!(
        stdout,
        cursor::MoveTo(50,17)
    )?;
    buttons::display_buttons(stdout)?;

    Ok(())
}
