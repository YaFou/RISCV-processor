#![no_std]

#[cfg(feature = "std")]
extern crate std;

pub mod constantes;
pub mod direction;
pub mod cell;
pub mod snake;
pub mod food;

use core::{convert::Infallible, time::Duration};

use hal::{pac::{Buttons, Joystick, Screen, Timer}, reset, time::delay};
use embedded_graphics::prelude::DrawTarget;
use embedded_graphics::prelude::Point;
use embedded_graphics::Pixel;
use hal::pac::Display;
use hal::random::Rng;

use constantes::{HIGHT_SCREEN, WIDTH_SCREEN, HIGHT_GAME, WIDTH_GAME, GREEN};
use direction::Direction;
use snake::Snake;
use food::Food;


#[derive(Debug, PartialEq, Eq)]
enum Status {
    Idle,
    Moving,
    Done,
}

fn left_pressed(btns: &Buttons, js: &Joystick) -> bool{
    btns.read(3)
    || js.read(0).west()
    || js.read(0).y()
}

fn right_pressed(btns: &Buttons, js: &Joystick) -> bool{
    btns.read(1)
    || js.read(0).east()
    || js.read(0).a()
}

fn down_pressed(btns: &Buttons, js: &Joystick) -> bool{
    btns.read(2)
    || js.read(0).south()
    || js.read(0).b()
}

fn up_pressed(btns: &Buttons, js: &Joystick) -> bool{
    btns.read(0)
    || js.read(0).north()
    || js.read(0).x()
}

fn reset_pressed(js: &Joystick) -> bool{
    js.read(0).start()
}

#[inline(always)]
pub fn main() -> ! {
    let mut screen = Screen::take().unwrap();
    let mut display = Display::take().unwrap();
    let buttons =  Buttons::take().unwrap();
    let joystick =  Joystick::take().unwrap();
    let time = Timer::take().unwrap();

    let mut status = Status::Idle;

    let mut snake = Snake::new(1);

    let mut the_food : Option<Food> = None;

    display_board(&mut screen, &snake).unwrap();

    loop {
        let start = time.now();

        let left_p = left_pressed(&buttons, &joystick);
        let right_p = right_pressed(&buttons, &joystick);
        let down_p = down_pressed(&buttons, &joystick);
        let up_p = up_pressed(&buttons, &joystick);
        let reset_p = reset_pressed(&joystick);

        match status {
            Status::Idle => {
                if snake.is_alive(){
                    if !(snake.d == Direction::Right) && !(snake.d == Direction::Left) && right_p {
                        snake.d = Direction::Right; 
                    } else if !(snake.d == Direction::Right) && !(snake.d == Direction::Left) && left_p {
                        snake.d = Direction::Left;
                    } else if !(snake.d == Direction::Down) && !(snake.d == Direction::Up) && down_p {
                        snake.d = Direction::Down; 
                    } else if !(snake.d == Direction::Down) && !(snake.d == Direction::Up) && up_p {
                        snake.d = Direction::Up;
                    }
                    status = Status::Moving; 
                }
                else {
                    status = Status::Done;
                }
            },
            Status::Moving => {
                    let dir = &snake.d;
                    snake.moved(*dir, &mut screen);
                    status = Status::Idle;
            },
            Status::Done => {
                if reset_p{
                    delay(Duration::from_millis(100));
                    reset();
                }
            },
        }

        if let Some(food) = the_food {
            if snake.right_to_eat(&food){
                snake.eat(&mut screen);
                the_food = None;
            }
        } 
        
        if the_food == None {
            new_food(&mut screen, &snake, &mut the_food);
        }

        let elapsed = time.now() - start;
        display.display_number(elapsed.as_millis() as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(100).saturating_sub(elapsed));
    }
}


fn display_board(target: &mut Screen, snake : &Snake)-> Result<(), Infallible>{
    for x in 0..WIDTH_SCREEN {
        for y in 0..HIGHT_SCREEN {
              let p = Pixel(
                Point::new(x as i32, y as i32),
                GREEN
            );
            target.draw_iter([p]).unwrap();
        }
    }
    snake.show(target);
    // if let Some(food) = the_food {
    //     food.show(target)
    // }
    Ok(())
}

fn new_food(target: &mut Screen, snake : &Snake, the_food : &mut Option<Food>) {
    let mut rng = Rng::new();
    let mut x = 2 + rng.random()%((WIDTH_GAME-4) as u32);
    let mut y = 2 + rng.random()%((HIGHT_GAME-4) as u32);
    while snake.on_snake(x as i32,y as i32) {
        x = 2 + rng.random()%((WIDTH_GAME-4) as u32);
        y = 2 + rng.random()%((HIGHT_GAME-4) as u32);
    }
    let food = Food::new(x as i32,y as i32);
    food.show(target);
    *the_food = Some(food);
}







