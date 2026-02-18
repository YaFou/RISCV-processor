use embedded_graphics::{prelude::*, primitives::Rectangle};
use hal::pac::Screen;

use crate::{game::{selection::Selection, state::State}, images::ImageManager, transform::scale::Scale, BACKGROUND};

const MIN_SIZE: u32 = 1 << 8;
const MAX_SIZE: u32 = 2 << 8;

const MIN_DELTA: u32 = 1 << 2;

pub fn selection_animation(state: &mut State, im: &ImageManager, screen: &mut Screen) {
    let c = state.common_mut();
    let selected = c.board.selected;
    let sel_size = &mut c.board.selection_size;
    let selection = c.selection;

    if let Some(sel) = selected {
        if let Some(selection) = selection {
            if sel == selection {
                select_animation(state, im, screen);
            } else {
                deselect_animation(state, im, screen);
            }
        } else {
            deselect_animation(state, im, screen);
        }
    } else {
        c.board.selected = selection;
        *sel_size = MIN_SIZE;
    }
}

fn select_animation(state: &mut State, im: &ImageManager, screen: &mut Screen) {
    let c = state.common_mut();
    let sel = c.board.selected.unwrap();
    let sel_size = &mut c.board.selection_size;
    
    if *sel_size < MAX_SIZE {
        let delta = (MAX_SIZE - *sel_size) / 2;
        *sel_size = if delta > MIN_DELTA {
            MAX_SIZE.wrapping_sub(delta)
        } else {
            MAX_SIZE
        };
        if let Some(card) = c.board.get(sel) {
            let scale = Scale::new(c.board.selection_size as i32);
            card.render_scaled(screen, im, &scale, &scale);
        }
    }
}

pub fn deselect_animation(state: &mut State, im: &ImageManager, screen: &mut Screen) {
    let c = state.common_mut();
    let sel = c.board.selected.unwrap();
    let sel_size = &mut c.board.selection_size;
    
    if *sel_size > MIN_SIZE {
        let prev_size = *sel_size;
        let delta = (*sel_size - MIN_SIZE) / 2;
        *sel_size = if delta > MIN_DELTA {
            MIN_SIZE.wrapping_add(delta)
        } else {
            MIN_SIZE
        };
        if let Some(card) = c.board.get(sel) {
            let prev_scale = Scale::new(prev_size as i32);
            let p1 = prev_scale.scale(10, 0);
            let p = card.get_pos() - Point::new(1, 1);
            let _ = screen
                .clipped(
                    &Rectangle::with_corners(
                        p - Point::new(p1.0, p1.0),
                        p + Point::new(p1.0, p1.0),
                    )
                ).clear(BACKGROUND);
            let scale = Scale::new(c.board.selection_size as i32);
            card.render_scaled(screen, im, &scale, &scale);
            
            // Top
            if let Some(card_up) = c.board.get(Selection {x: sel.x, y: sel.y.wrapping_sub(1)}) {
                card_up.render(screen, im);
            }
            // Bottom
            if let Some(card_up) = c.board.get(Selection {x: sel.x, y: sel.y.wrapping_add(1)}) {
                card_up.render(screen, im);
            }
            // Left
            if let Some(card_up) = c.board.get(Selection {x: sel.x.wrapping_sub(1), y: sel.y}) {
                card_up.render(screen, im);
            }
            // Right
            if let Some(card_up) = c.board.get(Selection {x: sel.x.wrapping_add(1), y: sel.y}) {
                card_up.render(screen, im);
            }
            // Top Left
            if let Some(card_up) = c.board.get(Selection {x: sel.x.wrapping_add(1), y: sel.y.wrapping_sub(1)}) {
                card_up.render(screen, im);
            }
            // Bottom Left
            if let Some(card_up) = c.board.get(Selection {x: sel.x.wrapping_add(1), y: sel.y.wrapping_add(1)}) {
                card_up.render(screen, im);
            }
            // Top Right
            if let Some(card_up) = c.board.get(Selection {x: sel.x.wrapping_sub(1), y: sel.y.wrapping_sub(1)}) {
                card_up.render(screen, im);
            }
            // Bottom Right
            if let Some(card_up) = c.board.get(Selection {x: sel.x.wrapping_sub(1), y: sel.y.wrapping_add(1)}) {
                card_up.render(screen, im);
            }
        }
    } else {
        c.board.selected = None;
    }
}
