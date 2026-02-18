use core::time::Duration;

use embedded_graphics::prelude::*;

use embedded_graphics::primitives::Rectangle;
use hal::pac::screen::{SCREEN_HEIGHT, SCREEN_WIDTH};
use hal::random::Rng;
use hal::time:: delay;
use hal::pac::{Buttons, Display, Joystick, Screen, Timer};

use crate::events::anything_pressed;
use crate::images::ImageManager;
use crate::render::image::Image;
use crate::transform::scale::Scale;
use crate::transform::Transform;
use crate::BACKGROUND;

const Y_THRES: u32 = SCREEN_HEIGHT - 50;
const Y_INIT: u32 = SCREEN_HEIGHT + 30;

fn slide_up(screen: &mut Screen, n: u32, start: u32, end: u32) {
    for y in start..end - n {
        for x in 0..SCREEN_WIDTH {
            let color = screen.read(x, y + n);
            screen.write(x, y, color);
        }
    }
}

fn fill_bottom(screen: &mut Screen, n: u32) {
    for y in SCREEN_HEIGHT - n..SCREEN_HEIGHT {
        for x in 0..SCREEN_WIDTH {
            screen.write(x, y, BACKGROUND);
        }
    }
}

fn random_spawn_number(rng: &mut Rng) -> usize {
    match rng.random() % 256 {
        0..1 => 4,
        1..2 => 3,
        2..4 => 2,
        4..8 => 1,
        _ => 0,
    }
}

fn random_angle(rng: &mut Rng) -> i8 {
    ((rng.random() % 32) as i32 - 16) as i8
}

fn random_pos(rng: &mut Rng) -> i32 {
    (rng.random() % 200) as i32 - 40
}

struct Spawn<'a> {
    image: Image<'a>,
    transform: Transform,
}

fn random_spawn<'a: 'b, 'b>(rng: &mut Rng, im: &'a ImageManager) -> Spawn<'b> {
    let random_bool = rng.random() % 2 > 0;
    let transform = Transform::rotate(
        Point::new(random_pos(rng), Y_INIT as i32),
        random_angle(rng) as i32,
    );

    let image = if random_bool {
        im.back()
    } else {
        let random_img = rng.random() % 24;
        im.front(random_img as usize)
    };

    Spawn {
        image,
        transform
    }
}

fn generate_spawn<'a, 'b: 'a>(array: &mut [Option<Spawn<'a>>], rng: &mut Rng, im: &'b ImageManager) {
    for _i in 0..random_spawn_number(rng) {
        insert_spawn(array, random_spawn(rng, im));
    }
}

fn insert_spawn<'a, 'b: 'a>(array: &mut [Option<Spawn<'a>>], spawn: Spawn<'b>) {
    for i in 0..array.len() {
        if array[i].is_none() {
            array[i] = Some(spawn);
            break;
        }
    }
}

fn draw_spawn(array: &mut [Option<Spawn<'_>>], screen: &mut Screen, n: u32) {
    let scale_2x = Scale::new(2 << 8);
    
    let aera = Rectangle::new(
        Point::new(0, (SCREEN_HEIGHT - n) as i32),
        Size::new(SCREEN_WIDTH, n),
    );

    for i in 0..array.len() {
        if let Some(spawn) = &mut array[i] {
            spawn.image.render_scaled_clipped(screen, &spawn.transform, &scale_2x, &scale_2x, &aera);

            if spawn.transform.translation.vector.y < (Y_THRES as i32) {
                array[i] = None;
                continue;
            } 

            spawn.transform.translation.vector.y -= n as i32;
        }
    }
}

pub fn start_animation(time: &Timer, screen: &mut Screen, im: &ImageManager, js: &Joystick, btns: &Buttons, display: &mut Display) {
    let mut spawn_array: [Option<Spawn<'_>>;8] = [const {None}; 8];
    let mut rng = Rng::new();
    
    screen.clear(BACKGROUND).unwrap();

    while !anything_pressed(js, btns) {
        let start = time.now();

        generate_spawn(&mut spawn_array, &mut rng, im);

        let n = 1;

        slide_up(screen, n, 0, SCREEN_HEIGHT);
        fill_bottom(screen, n);
        
        draw_spawn(&mut spawn_array, screen, n);
        
        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(50).saturating_sub(elapsed));
    }

    for i in 0..200 {
        let start = time.now();

        let n = 1;

        slide_up(screen, n, 0, SCREEN_HEIGHT);
        fill_bottom(screen, n);

        draw_spawn(&mut spawn_array, screen, n);
        
        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(50_u64.saturating_sub(i/4)).saturating_sub(elapsed));
    }
}
