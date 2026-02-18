#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod animation;
mod game;
mod images;

use core::{convert::Infallible, time::Duration};

use animation::Animation;
use embedded_graphics::Drawable;
use game::{cell::Cell, player::Player, state::State};
use hal::{
    pac::{Buttons, Display, Joystick, Screen, Timer},
    reset,
    time::delay,
};
use images::ImageManager;

#[derive(Debug, PartialEq, Eq)]
enum Status {
    Idle,
    Moving,
    Playing,
    Done,
}

fn left_pressed(btns: &Buttons, js: &Joystick, player: Player) -> bool {
    btns.read(3) // || js.read(player as u32).west() || js.read(player as u32).left()
}

fn right_pressed(btns: &Buttons, js: &Joystick, player: Player) -> bool {
    btns.read(1) // || js.read(player as u32).east() || js.read(player as u32).right()
}

fn down_pressed(btns: &Buttons, js: &Joystick, player: Player) -> bool {
    btns.read(2) // || js.read(player as u32).south() || js.read(player as u32).a()
}

fn reset_pressed(btns: &Buttons, js: &Joystick) -> bool {
    // js.read(0).start()
    // || js.read(1).start()
    btns.read(0)
}

#[inline(always)]
pub fn main() -> ! {
    let mut screen = Screen::take().unwrap();
    let buttons = Buttons::take().unwrap();
    let mut display = Display::take().unwrap();
    let joystick = Joystick::take().unwrap();
    let time = Timer::take().unwrap();
    let images = ImageManager::new().unwrap();

    let mut status = Status::Idle;
    let mut state = State::new();
    let mut animation = Animation::new();

    display_board(&mut screen, &images).unwrap();
    let mut target = Cell::new(state.col, 6);
    animation.init_position(target, &mut screen, &images, state.player);

    let mut animation_done = false;
    loop {
        let start = time.now();

        let left_p = left_pressed(&buttons, &joystick, state.player);
        let right_p = right_pressed(&buttons, &joystick, state.player);
        let down_p = down_pressed(&buttons, &joystick, state.player);
        let reset_p = reset_pressed(&buttons, &joystick);

        match status {
            Status::Idle => {
                if right_p {
                    state.right();
                    target = Cell::new(state.col, 6);
                    status = Status::Moving;
                } else if left_p {
                    state.left();
                    target = Cell::new(state.col, 6);
                    status = Status::Moving;
                } else if down_p {
                    if let Some(cell) = state.next() {
                        target = cell;
                        status = Status::Playing;
                    }
                }
            }
            Status::Moving => {
                if !(left_p || right_p) || animation_done {
                    status = Status::Idle;
                }
            }
            Status::Playing => {
                if animation_done {
                    if let Some(align) = state.play() {
                        align.draw(state.player.other(), &mut screen, &images);
                        target = Cell::new(10, 6);
                        status = Status::Done;
                    } else if state.full() {
                        target = Cell::new(10, 6);
                        status = Status::Done;
                    } else {
                        target = Cell::new(state.col, 6);
                        status = Status::Idle;
                    }
                    animation.init_position(target, &mut screen, &images, state.player);
                }
            }
            Status::Done => {}
        }

        if reset_p {
            delay(Duration::from_millis(100));
            reset();
        }

        if status != Status::Done {
            animation_done = animation.update(target, state.player, &mut screen, &images);
        }

        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(50).saturating_sub(elapsed));
    }
}

fn display_board(screen: &mut Screen, images: &ImageManager) -> Result<(), Infallible> {
    images.background().draw(screen)?;

    for x in 0..7 {
        for y in 0..6 {
            images.cell(x, y).draw(screen)?;
        }
    }

    Ok(())
}
