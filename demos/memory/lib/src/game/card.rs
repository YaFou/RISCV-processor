use embedded_graphics::prelude::Point;
use hal::pac::Screen;

use crate::{images::ImageManager, render::image::Image, transform::{orient::Orientation, scale::Scale, Transform}};

#[derive(Debug, Clone, Copy, Default)]
pub struct Card {
    pub returned: bool,
    pub image: usize,

    pub x: usize,
    pub y: usize,
}

impl Card {
    pub fn new(x: usize, y: usize, image: usize) -> Card {
        Card {
            returned: false,
            image,
            x,
            y,
        }
    }

    fn image<'a: 'b, 'b>(&self, im: &'a ImageManager) -> Image<'b> {
        if self.returned {
            im.front(self.image)
        } else {
            im.back()
        }
    }

    pub fn get_pos(&self) -> Point {
        Point::new(10, 10) + Point::new(10, 14) + Point::new(24 * self.x as i32, 24 * self.y as i32)
    }

    fn get_transform(&self) -> Transform {
        Transform::orient(self.get_pos(), Orientation::Rotate180)
    }
    
    fn get_transform_scaled(&self) -> Transform {
        Transform::orient(self.get_pos() - Point::new(1, 1), Orientation::Rotate0)
    }

    pub fn render(&self, screen: &mut Screen, im: &ImageManager) {
        self.image(im).render(screen, &self.get_transform());
    }
    
    pub fn render_scaled(&self, screen: &mut Screen, im: &ImageManager, scale_x: &Scale, scale_y: &Scale) {
        self.image(im).render_scaled(screen, &self.get_transform_scaled(), scale_x, scale_y);
    }
}
