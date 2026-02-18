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

use constantes::{HIGHT_SCREEN, WIDTH_SCREEN, HIGHT_GAME, WIDTH_GAME, GREEN, RED, BLUE};
use direction::Direction;
use snake::Snake;
use food::Food;


#[derive(Debug, PartialEq, Eq)]
enum Status {
    Idle,
    Moving,
    Done,
}

fn left_pressed(btns: &Buttons, js: &Joystick, player: u32) -> bool{
    btns.read(3)
    || js.read(player as u32).west()
    || js.read(player as u32).y()
}

fn right_pressed(btns: &Buttons, js: &Joystick, player: u32) -> bool{
    btns.read(1)
    || js.read(player as u32).east()
    || js.read(player as u32).a()
}

fn down_pressed(btns: &Buttons, js: &Joystick, player: u32) -> bool{
    btns.read(2)
    || js.read(player as u32).south()
    || js.read(player as u32).b()
}

fn up_pressed(btns: &Buttons, js: &Joystick, player: u32) -> bool{
    btns.read(0)
    || js.read(player as u32).north()
    || js.read(player as u32).x()
}

fn reset_pressed(js: &Joystick) -> bool{
    js.read(0).start()
    ||js.read(1).start()
}

#[inline(always)]
pub fn main() -> ! {
    let mut screen = Screen::take().unwrap();
    let mut display = Display::take().unwrap();
    let buttons =  Buttons::take().unwrap();
    let joystick =  Joystick::take().unwrap();
    let time = Timer::take().unwrap();

    let mut status = Status::Idle;

    let mut snake0 = Snake::new(0,RED);
    let mut snake1 = Snake::new(1,BLUE);

    let mut the_food : Option<Food> = None;

    display_board(&mut screen, &mut snake0, &mut snake1).unwrap();

    loop {
        let start = time.now();

        let left_p_0 = left_pressed(&buttons, &joystick, 0 as u32);
        let right_p_0 = right_pressed(&buttons, &joystick, 0 as u32);
        let down_p_0 = down_pressed(&buttons, &joystick, 0 as u32);
        let up_p_0 = up_pressed(&buttons, &joystick, 0 as u32);
        let reset_p = reset_pressed(&joystick);

        let left_p_1 = left_pressed(&buttons, &joystick, 1 as u32);
        let right_p_1 = right_pressed(&buttons, &joystick, 1 as u32);
        let down_p_1 = down_pressed(&buttons, &joystick, 1 as u32);
        let up_p_1 = up_pressed(&buttons, &joystick, 1 as u32);

        match status {
            Status::Idle => {
                let mut continu = false;
                if snake0.is_alive(&mut snake1){
                    move_snake(&mut snake0,right_p_0, left_p_0, up_p_0, down_p_0);
                    status = Status::Moving;
                    continu = true; 
                }else{
                    snake0.color = GREEN;
                }
                if snake1.is_alive(&mut snake0){
                    move_snake(&mut snake1,right_p_1, left_p_1, up_p_1, down_p_1);                    
                    status = Status::Moving; 
                    continu = true;
                }else{
                    snake1.color = GREEN;
                }
                if !continu {
                    status = Status::Done;
                }
            },
            Status::Moving => {
                    let dir0 = &snake0.d;
                    snake0.moved(*dir0, &mut screen);
                    let dir1 = &snake1.d;
                    snake1.moved(*dir1, &mut screen);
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
            if snake0.right_to_eat(&food){
                snake0.eat(&mut screen);
                the_food = None;
            }
            else if snake1.right_to_eat(&food){
                snake1.eat(&mut screen);
                the_food = None;
            }
        } 
        
        if the_food == None {
            new_food(&mut screen, &mut snake0, &mut snake1, &mut the_food);
        }

        let elapsed = time.now() - start;
        display.display_number(snake0.size.max(snake1.size) as isize);

        let elapsed = time.now() - start;
        delay(Duration::from_millis(100).saturating_sub(elapsed));
    }
}

fn move_snake(snake:&mut Snake, right_p : bool, left_p : bool, up_p : bool, down_p : bool){
    if !(snake.d == Direction::Right) && !(snake.d == Direction::Left) && right_p {
        snake.d = Direction::Right; 
    } else if !(snake.d == Direction::Right) && !(snake.d == Direction::Left) && left_p {
        snake.d = Direction::Left;
    } else if !(snake.d == Direction::Down) && !(snake.d == Direction::Up) && down_p {
        snake.d = Direction::Down; 
    } else if !(snake.d == Direction::Down) && !(snake.d == Direction::Up) && up_p {
        snake.d = Direction::Up;
    }
}

fn display_board(target: &mut Screen, snake0:&mut Snake, snake1:&mut Snake)-> Result<(), Infallible>{
    for x in 0..WIDTH_SCREEN {
        for y in 0..HIGHT_SCREEN {
              let p = Pixel(
                Point::new(x as i32, y as i32),
                GREEN
            );
            target.draw_iter([p]).unwrap();
        }
    }
    snake0.show(target);
    snake1.show(target);
    Ok(())
}

fn new_food(target: &mut Screen, snake0:&mut Snake, snake1:&mut Snake, the_food : &mut Option<Food>) {
    let mut rng = Rng::new();
    let mut x = 2 + rng.random()%((WIDTH_GAME-4) as u32);
    let mut y = 2 + rng.random()%((HIGHT_GAME-4) as u32);
    while snake0.on_snake(x as i32,y as i32) || snake1.on_snake(x as i32,y as i32){
        x = 2 + rng.random()%((WIDTH_GAME-4) as u32);
        y = 2 + rng.random()%((HIGHT_GAME-4) as u32);
    }
    let food = Food::new(x as i32,y as i32);
    food.show(target);
    *the_food = Some(food);
}



