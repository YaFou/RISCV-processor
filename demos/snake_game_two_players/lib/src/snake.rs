use hal::pac::screen::Color;
use embedded_graphics::prelude::DrawTarget;
use embedded_graphics::prelude::Point;
use embedded_graphics::Pixel;
use hal::pac::Screen;

use super::constantes::{HIGHT_GAME, WIDTH_GAME, SIZE_PIXEL, GREEN, BLACK};
use super::direction::Direction;
use super::cell::Cell;
use super::food::Food;

#[derive(Debug, Clone)]
pub struct Snake {
    pub id : u8,
    pub color : Color,
    pub size : usize,
    pub snake_body: [Cell;255],
    pub d: Direction,
}

impl Snake {
    pub const fn new(id : u8, c : Color) -> Snake {
        let mut snake_body = [Cell::new(0,0);255];
        snake_body[0] = Cell::new(WIDTH_GAME/2 - 5 + 10*(id as i32), HIGHT_GAME/2);
        let size : usize = 1;
        let d : Direction = Direction::Up;
        Snake {
            id,
            color : c,
            size,
            snake_body,
            d,
        }
    }

    pub fn is_alive(&self, other: &mut Snake) -> bool {
        let x = self.snake_body[0].x;
        let y = self.snake_body[0].y;
        let mut b = x > 0 && x < WIDTH_GAME - 1 && y < HIGHT_GAME - 1 && y > 0;
        if b {
            for k in 2..self.size{
                if x == self.snake_body[k].x && y == self.snake_body[k].y {
                    b = false;
                    break;
                }
            }
            if b {
                for k in 0..other.size{
                    if x == other.snake_body[k].x && y == other.snake_body[k].y {
                        b = false;
                        break;
                    }
                }
            }
        }
        b
    }

    pub fn right_to_eat(&self, food : &Food) -> bool {
        let current_cell = self.snake_body[0];
        current_cell.x == food.cell.x && current_cell.y == food.cell.y
    }

    pub fn eat(&mut self,target: &mut Screen){
        self.size += 1;
        let current_cell = self.snake_body[0];
        for i in 0..self.size {
            self.snake_body[self.size - i as usize] = self.snake_body[self.size - (i + 1) as usize]
        }
        self.snake_body[0] = current_cell + Cell::unit(self.d);
        self.snake_body[0].color(target, self.color);
        self.printhead(target);
            if self.size > 1 {
                self.snake_body[1].color(target, self.color);
            }
    }

    pub fn on_snake(&self, x : i32, y : i32) -> bool{
        let mut b = false;
        for k in 0..self.size{
            if x == self.snake_body[k].x && y == self.snake_body[k].y {
                b = true;
                break;
            }
        }
        b
    } 

    pub fn moved(&mut self, direction : Direction, target: &mut Screen){
        if self.color == GREEN {
            if self.size != 0{
                self.show(target);
                self.size = 0;
            }
        }
        else {
            let current_cell = self.snake_body[0];
            self.d = direction;
            for i in 0..self.size {
                self.snake_body[self.size - i as usize] = self.snake_body[self.size - (i + 1) as usize]
            }
            self.snake_body[0] = current_cell + Cell::unit(direction);
            self.snake_body[0].color(target, self.color);
            self.printhead(target);
            if self.size > 1 {
                self.snake_body[1].color(target, self.color);
            }
            self.snake_body[self.size].color(target, GREEN); 
        }
    }

    pub fn show(&self,target: &mut Screen){
        for k in 0..self.size {
            let cell = &self.snake_body[k];
            cell.color(target, self.color);
        }
    }

    pub fn printhead(&self, target: &mut Screen){
        fn pix(x : i32,y :i32, c:Color, target: &mut Screen){
            let p = Pixel(
                Point::new(x, y),
                c
            );
            target.draw_iter([p]).unwrap();
        }
        let x = self.snake_body[0].x;
        let y = self.snake_body[0].y;
        match self.d {
            Direction::Up => {
                pix(x*SIZE_PIXEL + 0, y*SIZE_PIXEL + 0, self.color, target);
                pix(x*SIZE_PIXEL + 4, y*SIZE_PIXEL + 0, self.color, target);
                pix(x*SIZE_PIXEL + 1, y*SIZE_PIXEL + 0, BLACK, target);
                pix(x*SIZE_PIXEL + 3, y*SIZE_PIXEL + 0, BLACK, target);
            }
            Direction::Down => {
                pix(x*SIZE_PIXEL + 0, y*SIZE_PIXEL + 4, self.color, target);
                pix(x*SIZE_PIXEL + 4, y*SIZE_PIXEL + 4, self.color, target);
                pix(x*SIZE_PIXEL + 1, y*SIZE_PIXEL + 4, BLACK, target);
                pix(x*SIZE_PIXEL + 3, y*SIZE_PIXEL + 4, BLACK, target);
            }
            Direction::Left => {
                pix(x*SIZE_PIXEL + 0, y*SIZE_PIXEL + 0, self.color, target);
                pix(x*SIZE_PIXEL + 0, y*SIZE_PIXEL + 4, self.color, target);
                pix(x*SIZE_PIXEL + 0, y*SIZE_PIXEL + 1, BLACK, target);
                pix(x*SIZE_PIXEL + 0, y*SIZE_PIXEL + 3, BLACK, target);
            }
            Direction::Right => {
                pix(x*SIZE_PIXEL + 4, y*SIZE_PIXEL + 0, self.color, target);
                pix(x*SIZE_PIXEL + 4, y*SIZE_PIXEL + 4, self.color, target);
                pix(x*SIZE_PIXEL + 4, y*SIZE_PIXEL + 1, BLACK, target);
                pix(x*SIZE_PIXEL + 4, y*SIZE_PIXEL + 3, BLACK, target);
            }
        }
    }
}


