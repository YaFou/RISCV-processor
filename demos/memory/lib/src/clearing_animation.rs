use core::time::Duration;

use embedded_graphics::prelude::*;

use embedded_graphics::primitives::Rectangle;
use hal::pac::screen::{Color, SCREEN_HEIGHT, SCREEN_WIDTH};
use hal::time:: delay;
use hal::pac::{Display, Screen, Timer};

use crate::game::card::Card;
use crate::images::ImageManager;
use crate::math::Bezier;
use crate::transform::Transform;
use crate::BACKGROUND;

struct Animation<'a> {
    i: i32,
    position: Bezier<'a, 4, Point>,
    angle: Bezier<'a, 4, isize>,
    buffer: [[Color; 50]; 50],
    buffer_pos: Point,
    x: usize,
    y: usize,
}

fn get_pos(x: usize, y: usize) -> Point {
    Point::new(10, 14) + Point::new(24 * x as i32, 24 * y as i32)
}

const DP1: Point = Point::new(1, 130);
const DP2: Point = Point::new(0, 50);
const DP3: Point = Point::new(1, 10);

const K: i32 = 128;

fn generate_animation<'a>(card: &Card, table: &'a [usize; 4]) -> Animation<'a> {
    let p4 = get_pos(card.x, card.y);

    Animation {
        i: 0,
        position: Bezier::new([p4, DP3 + p4, DP2 + p4, DP1 + p4], &table),
        angle: Bezier::new([128, 128, 128, 128], &table),
        buffer: [[BACKGROUND; 50]; 50],
        buffer_pos: Point::new(-50, -50),
        x: card.x,
        y: card.y,
    }
}

fn generate_transform<const K: i32>(animation: &Animation<'_>) -> Transform {
    let i = animation.i;
    let position = animation.position.value::<K>(i);
    let angle = animation.angle.value::<K>(0) as i32;
    
    Transform::rotate(position, angle)
}

fn render_buffer<const H: usize, const W: usize>(buffer: &[[Color; H]; W], pos: Point, screen: &mut Screen) {
    for p in Rectangle::new(Point::zero(), Size::new(W as u32, H as u32)).points() {
        screen.write_point(pos + p, buffer[p.x as usize][p.y as usize]);
    }
}

fn copy_buffer<const H: usize, const W: usize>(buffer: &mut [[Color; H]; W], pos: Point, screen: &mut Screen) {
    for p in Rectangle::new(Point::zero(), Size::new(W as u32, H as u32)).points() {
        buffer[p.x as usize][p.y as usize] = screen.read((pos.x + p.x) as u32, (pos.y + p.y) as u32);
    }
}

fn attenuate(c1: Color, c2: Color) -> Color {
    Color::new(
        ((3 * c1.r() as u32 + c2.r() as u32) >> 2) as u8,
        ((3 * c1.g() as u32 + c2.g() as u32) >> 2) as u8,
        ((3 * c1.b() as u32 + c2.b() as u32) >> 2) as u8,
    )
}

fn attenuate_rect(screen: &mut Screen, rect: &Rectangle) {
    for p in rect.points() {
        let color = screen.read(p.x as u32, p.y as u32);
        screen.write_point(p, attenuate(color, BACKGROUND));
    }
}

pub fn clearing_animation(time: &Timer, cards: &[Card; 2], screen: &mut Screen, im: &ImageManager, display: &mut Display) {
    let nck_table = [1,2,2,1];

    let image = &im.front[cards[0].image];

    // let mut a0 = generate_animation(&cards[0], &nck_table);
    // let mut a1 = generate_animation(&cards[1], &nck_table);

    let r0 = Rectangle::new(get_pos(cards[0].x, cards[0].y), Size::new(20, 20));
    let r1 = Rectangle::new(get_pos(cards[1].x, cards[1].y), Size::new(20, 20));

    for _ in 0..15 {
        let start = time.now();

        /*render_buffer(&a0.buffer, a0.buffer_pos, screen);
        render_buffer(&a1.buffer, a1.buffer_pos, screen);
        
        let transform0 = generate_transform::<K>(&a0);
        a0.buffer_pos = transform0.transform(Point::new(10, 10), Point::zero()) - Point::new(4, 4);
        copy_buffer(&mut a0.buffer, a0.buffer_pos, screen);

        let transform1 = generate_transform::<K>(&a1);
        a1.buffer_pos = transform1.transform(Point::new(10, 10), Point::zero()) - Point::new(4, 4);
        copy_buffer(&mut a1.buffer, a1.buffer_pos, screen);
    
        for (point, color) in image.bounding_box().points().zip(image.pixels()) {
            if color == Color::GREEN {
                continue;
            }
            let point0 = transform0.transform(point, Point::zero());
            let point1 = transform1.transform(point, Point::zero());
            screen.write_point(point0, color);
            screen.write_point(point1, color);
        }

        a0.i += 1;
        a1.i += 1;*/

        attenuate_rect(screen, &r0);
        attenuate_rect(screen, &r1);
        
        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(40).saturating_sub(elapsed));
    }
    
    let _ = screen.clipped(&r0).clear(BACKGROUND);
    let _ = screen.clipped(&r1).clear(BACKGROUND);
}
