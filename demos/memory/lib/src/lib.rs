#![no_std]

#[cfg(feature = "std")]
extern crate std;

mod events;
mod game;
mod images;
mod math;
mod render;
mod transform;

mod start_animation;
mod layout_animation;
mod selection_animation;
mod return_animation;
mod clearing_animation;

use core::time::Duration;

use clearing_animation::clearing_animation;
use events::EventManager;
use game::{selection::Selection, state::State};
use hal::{pac::{screen::Color, Buttons, Display, Joystick, Leds, Screen, Timer}, random::Rng, time::delay};
use images::ImageManager;
use layout_animation::layout_animation;
use return_animation::return_animation;
use selection_animation::selection_animation;
use start_animation::start_animation;

const BACKGROUND: Color = Color::new(0, 100, 50);

#[inline(always)]
pub fn main() -> ! {
    let time = Timer::take().unwrap();
    let mut screen = Screen::take().unwrap();
    let im = ImageManager::new().unwrap();
    let js = Joystick::take().unwrap();
    let btns = Buttons::take().unwrap();
    let mut display = Display::take().unwrap();
    let mut leds = Leds::take().unwrap();

    start_animation(&time, &mut screen, &im, &js, &btns, &mut display);

    let mut rng = Rng::new();
    let mut state = State::new(&mut rng);
    let mut events = EventManager::new();
    
    let mut scores = [0; 2];

    loop {
        let start = time.now();

        let just_pressed = events.just_pressed(state.common().player as usize, &js, &btns);

        if state.selecting() {
            let c = state.common_mut();
            if just_pressed.north() {
                c.selection = Some(if let Some(sel) = c.selection {
                    sel.next_up(&c.board)
                } else {
                    Selection::new(&c.board)
                });
            }
            if just_pressed.south() {
                c.selection = Some(if let Some(sel) = c.selection {
                    sel.next_down(&c.board)
                } else {
                    Selection::new(&c.board)
                });
            }
            if just_pressed.east() {
                c.selection = Some(if let Some(sel) = c.selection {
                    sel.next_right(&c.board)
                } else {
                    Selection::new(&c.board)
                });
            }
            if just_pressed.west() {
                c.selection = Some(if let Some(sel) = c.selection {
                    sel.next_left(&c.board)
                } else {
                    Selection::new(&c.board)
                });
            }
            selection_animation(&mut state, &im, &mut screen);
        }

        match &mut state {
            State::Returned0(c) => {
                if just_pressed.a() {
                    if c.selection.is_some() {
                        if let Some(_card) = c.board.get(c.selection.unwrap()) {
                            state = State::Returning1(c.clone(), c.selection.unwrap(), 0);
                        }
                    }
                }
            },
            State::Returning1(c, sel, progress) => {
                if *progress < 128 {
                    *progress += 4;
                    return_animation(c, *sel, *progress, &mut screen, &im);
                } else {
                    state = State::Returned1(c.clone(), *sel);
                }
            },
            State::Returned1(c, sel) => {
                if just_pressed.a() && c.selection.is_some() {
                    if let Some(card) = c.board.get(c.selection.unwrap()) {
                        if !card.returned {
                            state = State::Returning2(c.clone(), *sel, c.selection.unwrap(), 0);
                        }
                    }
                }
            },
            State::Returning2(c, sel1, sel2, progress) => {
                if *progress < 128 {
                    *progress += 4;
                    return_animation(c, *sel2, *progress, &mut screen, &im);
                } else if *progress == 128 {
                    *progress += 1;
                    c.selection = None;
                } else if *progress < 30 + 128 {
                    *progress += 1;
                    selection_animation(&mut state, &im, &mut screen);
                } else {
                    state = State::Waiting2(c.clone(), *sel1, *sel2, 0);
                }
            },
            State::Waiting2(c, sel1, sel2, progress) => {
                *progress += 4;
                if just_pressed.a() || *progress > 128 {
                    if let Some(card1) = c.board.get(*sel1) {
                        if let Some(card2) = c.board.get(*sel2) {
                            if card1.image == card2.image  {
                                state = State::Matching2(c.clone(), *sel1, *sel2, 0);
                            } else {
                                c.selection = None;
                                state = State::Reseting2(c.clone(), *sel1, *sel2, 0);
                            }
                        } else {
                        }
                    } else {
                    }
                }
                selection_animation(&mut state, &im, &mut screen);
            },
            State::Reseting2(c, sel1, sel2, progress) => {
                if *progress == 0 {
                    *progress += 1;
                    c.selection = Some(*sel2);
                } else if *progress < 30 {
                    *progress += 1;
                    selection_animation(&mut state, &im, &mut screen);
                } else if *progress < 30 + 128 {
                    *progress += 4;
                    return_animation(c, *sel2, *progress - 30, &mut screen, &im);
                } else if *progress == 30 + 128 {
                    *progress += 1;
                    c.selection = Some(*sel1);
                } else if *progress < 60 + 128 {
                    *progress += 1;
                    selection_animation(&mut state, &im, &mut screen);
                } else if *progress < 60 + 256 {
                    *progress += 4;
                    return_animation(c, *sel1, *progress - (128 + 60), &mut screen, &im);
                } else {
                    c.player = c.player.other();
                    c.selection = None;
                    state = State::Returned0(c.clone());
                }
            },
            State::Matching2(c, sel1, sel2, _) => {
                clearing_animation(&time, &[c.board.take(*sel1).unwrap(), c.board.take(*sel2).unwrap()], &mut screen, &im, &mut display);
                scores[c.player as usize] += 1;
                if c.board.empty() {
                    state = State::new(&mut rng);
                } else {
                    // c.player = c.player.other();
                    state = State::Returned0(c.clone());
                }
            },
            State::Starting(c) => {
                c.player = c.player.other();
                if just_pressed.start() {
                    c.player = c.player.other();
                    layout_animation(&time, &mut screen, &im, &mut display);
                    state = State::Returned0(c.clone());
                }
            }
        }


        leds.write_raw(scores[0] + (scores[1] << 5));
        
        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(20).saturating_sub(elapsed));
    }
}
