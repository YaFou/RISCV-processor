#![no_std]

use embedded_graphics::mono_font::MonoTextStyle;
use embedded_graphics::mono_font::ascii::FONT_5X7;
use embedded_graphics::prelude::*;
use embedded_graphics::text::Text;
use embedded_graphics::text::renderer::CharacterStyle;
use hal::pac::screen::Color;
use hal::pac::{Keyboard, Screen};

#[cfg(feature = "std")]
extern crate std;

const LINES: usize = 12;
const COLUMNS: usize = 32;

struct Cursor {
    column: usize,
    line: usize,
}

impl Cursor {
    fn new() -> Self {
        Self { line: 0, column: 0 }
    }

    fn draw(&self, screen: &mut Screen, color: Color) {
        for i in 0..4 {
            screen.write(
                1 + self.column as u32 * 5 + i,
                10 + 10 * self.line as u32,
                color,
            );
        }
    }

    fn up(&mut self, screen: &mut Screen) {
        self.draw(screen, Color::BLACK);
        self.line = self.line.saturating_sub(1);
        self.draw(screen, Color::CSS_GRAY);
    }

    fn down(&mut self, screen: &mut Screen) {
        self.draw(screen, Color::BLACK);
        self.line = (self.line + 1).min(LINES - 1);
        self.draw(screen, Color::CSS_GRAY);
    }

    fn left(&mut self, screen: &mut Screen) {
        self.draw(screen, Color::BLACK);

        if self.column == 0 {
            if self.line > 0 {
                self.line -= 1;
                self.column = COLUMNS - 1;
            }
        } else {
            self.column -= 1;
        }

        self.draw(screen, Color::CSS_GRAY);
    }

    fn right(&mut self, screen: &mut Screen) {
        self.draw(screen, Color::BLACK);

        if self.column == COLUMNS - 1 {
            if self.line < LINES - 1 {
                self.line += 1;
                self.column = 0;
            }
        } else {
            self.column += 1;
        }

        self.draw(screen, Color::CSS_GRAY);
    }

    fn enter(&mut self, screen: &mut Screen) {
        if self.line < LINES - 1 {
            self.down(screen);
            self.draw(screen, Color::BLACK);
            self.column = 0;
            self.draw(screen, Color::CSS_GRAY);
        }
    }
}

struct Buffer {
    s: [[u8; COLUMNS]; LINES],
}

impl Buffer {
    fn new() -> Self {
        Self {
            s: [[0x20; COLUMNS]; LINES],
        }
    }

    fn write_at(&mut self, cursor: &Cursor, c: u8, screen: &mut Screen) {
        self.s[cursor.line][cursor.column] = c;

        let mut style = MonoTextStyle::new(&FONT_5X7, Color::WHITE);
        style.set_background_color(Some(Color::BLACK));
        Text::new(
            str::from_utf8(&self.s[cursor.line]).unwrap(),
            Point::new(1, (8 + 10 * cursor.line) as i32),
            style,
        )
        .draw(screen)
        .unwrap();
    }
}

#[inline(always)]
pub fn main() -> ! {
    let mut screen = Screen::take().unwrap();
    let mut keyboard = Keyboard::take().unwrap();
    screen.clear(Color::BLACK).unwrap();
    let mut cursor = Cursor::new();
    let mut buffer = Buffer::new();
    cursor.draw(&mut screen, Color::CSS_GRAY);

    loop {
        keyboard.fetch_ascii_table();

        for c in 0..128 {
            if keyboard.key_just_pressed(c) {
                match c {
                    0x08 => {
                        // backspace
                        buffer.write_at(&cursor, 0x20, &mut screen);
                        cursor.left(&mut screen);
                    }
                    0x0d => cursor.enter(&mut screen),
                    0x11 => cursor.up(&mut screen),
                    0x12 => cursor.down(&mut screen),
                    0x13 => cursor.left(&mut screen),
                    0x14 => cursor.right(&mut screen),
                    _ => {
                        buffer.write_at(&cursor, c, &mut screen);
                        cursor.right(&mut screen);
                    }
                }
            }
        }
    }
}
