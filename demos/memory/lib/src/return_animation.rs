use embedded_graphics::{prelude::*, primitives::Rectangle};
use hal::pac::Screen;

use crate::{game::{selection::Selection, state::CommonState}, images::ImageManager, math::cos, transform::scale::Scale, BACKGROUND};

pub fn return_animation(common: &mut CommonState, sel: Selection, progress: u32, screen: &mut Screen, im: &ImageManager) {
    if let Some(card) = common.board.get_mut(sel) {
        let scale = Scale::new((cos(progress as i32).abs() * 2 << 8) / 256);
        
        if progress == 64 {
            card.returned = !card.returned;
        }

        if progress < 64 {
            let prev_scale = Scale::new((cos(progress.saturating_sub(1) as i32).abs() * 2 << 8) / 256);
            let p1 = prev_scale.scale(10, 0);
            let p = card.get_pos() - Point::new(1, 1);
            let _ = screen
                .clipped(
                    &Rectangle::with_corners(
                        p - Point::new(p1.0 - 1, 20),
                        p + Point::new(p1.0 - 1, 20),
                    )
                ).clear(BACKGROUND);
            card.render_scaled(screen, im, &scale, &Scale::new(2 << 8));
            
            // Top
            if let Some(card_up) = common.board.get(Selection {x: sel.x, y: sel.y.wrapping_sub(1)}) {
                card_up.render(screen, im);
            }
            // Bottom
            if let Some(card_up) = common.board.get(Selection {x: sel.x, y: sel.y.wrapping_add(1)}) {
                card_up.render(screen, im);
            }
            // Left
            if let Some(card_up) = common.board.get(Selection {x: sel.x.wrapping_sub(1), y: sel.y}) {
                card_up.render(screen, im);
            }
            // Right
            if let Some(card_up) = common.board.get(Selection {x: sel.x.wrapping_add(1), y: sel.y}) {
                card_up.render(screen, im);
            }
            // Top Left
            if let Some(card_up) = common.board.get(Selection {x: sel.x.wrapping_add(1), y: sel.y.wrapping_sub(1)}) {
                card_up.render(screen, im);
            }
            // Bottom Left
            if let Some(card_up) = common.board.get(Selection {x: sel.x.wrapping_add(1), y: sel.y.wrapping_add(1)}) {
                card_up.render(screen, im);
            }
            // Top Right
            if let Some(card_up) = common.board.get(Selection {x: sel.x.wrapping_sub(1), y: sel.y.wrapping_sub(1)}) {
                card_up.render(screen, im);
            }
            // Bottom Right
            if let Some(card_up) = common.board.get(Selection {x: sel.x.wrapping_sub(1), y: sel.y.wrapping_add(1)}) {
                card_up.render(screen, im);
            }
            // clear
        } else {
            card.render_scaled(screen, im, &scale, &Scale::new(2 << 8));
        }
    }
}
