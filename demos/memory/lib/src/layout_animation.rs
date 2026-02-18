use core::time::Duration;

use embedded_graphics::prelude::*;

use embedded_graphics::primitives::Rectangle;
use hal::pac::screen::{Color, SCREEN_HEIGHT, SCREEN_WIDTH};
use hal::time:: delay;
use hal::pac::{Display, Screen, Timer};

use crate::images::ImageManager;
use crate::math::Bezier;
use crate::transform::Transform;
use crate::BACKGROUND;

struct Animation<'a> {
    i: i32,
    position: Bezier<'a, 4, Point>,
    angle: Bezier<'a, 4, isize>,
    // buffer: [[Color; 50]; 50],
    buffer_pos: Point,
    _x: usize,
    _y: usize,
}

fn get_pos(x: usize, y: usize) -> Point {
    Point::new(10, 14) + Point::new(24 * x as i32, 24 * y as i32)
}

const P1: Point = Point::new(-30, 80);
const P2: Point = Point::new(-30, 60);
const DP3: Point = Point::new(-20, 0);

const K: i32 = 96;
const N: usize = 6;

fn generate_animation(x: usize, y: usize, table: &[usize; 4]) -> Animation<'_> {
    let p4 = get_pos(x, y);
    let p3 = p4 + DP3;

    Animation {
        i: 0,
        position: Bezier::new([p4, p3, P2, P1], &table),
        angle: Bezier::new([0, 16, 120, 128], &table),
        // buffer: [[BACKGROUND; 50]; 50],
        buffer_pos: Point::new(-50, 50),
        _x: x,
        _y: y,
    }
}

fn generate_transform<const K: i32>(animation: &Animation<'_>) -> Transform {
    let i = animation.i;
    let position = animation.position.value::<K>(K - i);
    let angle = animation.angle.value::<K>(i) as i32;
    
    Transform::rotate(position, angle)
}

fn add_animation<'a, 'b: 'a>(i: usize, animations: &mut [Option<Animation::<'a>>; N], table: &'b [usize; 4]) {
    let a = generate_animation(5 - (i % 6), i / 6, table);
    animations[i % N] = Some(a);
}

#[allow(unused)]
fn render_buffer<const H: usize, const W: usize>(buffer: &[[Color; H]; W], pos: Point, screen: &mut Screen) {
    for p in Rectangle::new(Point::zero(), Size::new(W as u32, H as u32)).points() {
        screen.write_point(pos + p, buffer[p.x as usize][p.y as usize]);
    }
}

#[allow(unused)]
fn copy_buffer<const H: usize, const W: usize>(buffer: &mut [[Color; H]; W], pos: Point, screen: &mut Screen) {
    for p in Rectangle::new(Point::zero(), Size::new(W as u32, H as u32)).points() {
        buffer[p.x as usize][p.y as usize] = screen.read((pos.x + p.x) as u32, (pos.y + p.y) as u32);
    }
}

fn render_animation(a: &mut Animation, screen: &mut Screen, im: &ImageManager) {
    //render_buffer(&a.buffer, a.buffer_pos, screen);
    let _ = screen.clipped(&Rectangle::new(a.buffer_pos, Size::new(30, 30))).clear(BACKGROUND);
    
    let transform = generate_transform::<K>(&a);
    a.buffer_pos = transform.transform(Point::new(10, 10), Point::zero()) - Point::new(15, 15);
    
    //copy_buffer(&mut a.buffer, a.buffer_pos, screen);

    for (point, color) in im.back.bounding_box().points().zip(im.back.pixels()) {
        if color == Color::GREEN {
            continue;
        }
        let point = transform.transform(point, Point::zero());
        screen.write_point(point, color);
    }
}

#[allow(unused)]
fn clear_screen(d: u8, screen: &mut Screen) {
    for x in 0..SCREEN_WIDTH {
        for y in 0..SCREEN_HEIGHT {
            screen.write(x, y, BACKGROUND);
        }
    }
}

fn render_animations(animations: &mut [Option<Animation>; N], im: &ImageManager, screen: &mut Screen) {
    // screen.clear(BACKGROUND);
    for a in animations {
        if let Some(mut a) = a.as_mut() {
            render_animation(&mut a, screen, im);
        }
    }
    //clear_screen(d2, screen);
}

fn update_animations(animations: &mut [Option<Animation>; N], _screen: &mut Screen, _im: &ImageManager) {
    for i in 0..animations.len() {
        if let Some(a) = &mut animations[i] {
            a.i += 1;
            if a.i > K {
                /*screen.clipped(&Rectangle::new(a.buffer_pos, Size::new(30, 30))).clear(BACKGROUND);
                im.back().render(
                    screen,
                    &Transform::orient(
                        get_pos(a.x, a.y) + Point::new(10, 10),
                        crate::transform::orient::Orientation::Rotate180
                    )
                );*/
                animations[i] = None;
            }
        }
    }
}

fn len(animations: &[Option<Animation>; N]) -> usize {
    let mut l = 0;
    for a in animations {
        if a.is_some() {
            l += 1;
        }
    }

    l
}

fn rerender(n: usize, im: &ImageManager, screen: &mut Screen) {
    for i in n.saturating_sub(9)..n.min(24) {
        let p = get_pos(5 - (i % 6), i / 6);
        for (point, color) in im.back.bounding_box().points().zip(im.back.pixels()) {
            if color == Color::GREEN {
                continue;
            }
            let point = point + p;
            screen.write_point(point, color);
        }
    }
}

pub fn layout_animation(time: &Timer, screen: &mut Screen, im: &ImageManager, display: &mut Display) {
    screen.clear(BACKGROUND).unwrap();

    let nck_table = [1,2,2,1];

    let mut animations = [const {None}; N];
    
    let mut i = 1;
    let mut n = 1;

    add_animation(0, &mut animations, &nck_table);
    while len(&animations) > 0 {
        let start = time.now();

        if i % (K as usize / N + 1) == 0 && n < 24{
            add_animation(n, &mut animations, &nck_table);
            n += 1;
        }

        render_animations(&mut animations, im, screen);
        update_animations(&mut animations, screen, im);
        rerender(n - len(&animations), im, screen);
        
        i += 1;
        
        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(20).saturating_sub(elapsed));
    }
}
