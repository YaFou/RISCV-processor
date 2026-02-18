use embedded_graphics::prelude::Point;

use crate::math::{sin, tan};

use super::{orient::Orientation, shear::Shear};


pub struct Rotation {
    orientation: Orientation,
    horizontal_shear: Shear,
    vertical_shear: Shear,
}

impl Rotation {
    pub fn new(angle: i32) -> Rotation {
        
        let orient = Orientation::new(angle);
        
        let mut precise_angle = angle.wrapping_sub(orient.angle());
        if precise_angle > 128 {
            precise_angle -= 2 * 128;
        }

        let horizontal_skew = - tan(precise_angle / 2);
        let horizontal_shear = Shear::new(super::Direction::Horizontal, horizontal_skew);
        
        let vertical_skew = sin(precise_angle);
        let vertical_shear = Shear::new(super::Direction::Vertical, vertical_skew);
        
        Rotation {
            orientation: orient,
            horizontal_shear,
            vertical_shear
        }
    }

    pub fn vtable(&self) -> &[i32; 128] {
        self.vertical_shear.table()
    }

    pub fn htable(&self) -> &[i32; 128] {
        self.horizontal_shear.table()
    }

    #[inline(never)]
    #[unsafe(no_mangle)]
    pub fn rotate(&self, point: Point, center: Point) -> Point {
        let point = self.orientation.orient(point, center);
        let point = self.horizontal_shear.shear(point, center);
        let point = self.vertical_shear.shear(point, center);
        let point = self.horizontal_shear.shear(point, center);

        point
    }
}
