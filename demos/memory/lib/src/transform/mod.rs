#![allow(unused)]

pub mod clip;
pub mod orient;
pub mod rotate;
pub mod scale;
pub mod shear;
pub mod translate;

use clip::Clip;
use embedded_graphics::prelude::*;
use orient::Orientation;
use rotate::Rotation;
use scale::Scale;
use shear::Shear;
use translate::Translation;

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Horizontal,
    Vertical,
}

impl Direction {
    #[allow(unused)]
    #[inline(always)]
    fn get_line(&self, point: &Point) -> i32 {
        match self {
            Direction::Horizontal => point.x,
            Direction::Vertical => point.y,
        }
    }

    #[inline(always)]
    fn get_line_mut<'a>(&self, point: &'a mut Point) -> &'a mut i32 {
        match self {
            Direction::Horizontal => &mut point.x,
            Direction::Vertical => &mut point.y,
        }
    }

    #[inline(always)]
    fn get_row(&self, point: &Point) -> i32 {
        match self {
            Direction::Horizontal => point.y,
            Direction::Vertical => point.x,
        }
    }
}

enum Transformation {
    Orientation(Orientation),
    Rotation(Rotation),
    Shear2(Shear, Shear),
}

impl Transformation {
    #[inline(always)]
    fn transform(&self, point: Point, center: Point) -> Point {
        match self {
            Transformation::Orientation(orientation) => orientation.orient(point, center),
            Transformation::Rotation(rotation) => rotation.rotate(point, center),
            Transformation::Shear2(hshear, vshear) => hshear.shear(vshear.shear(point, center), center),
        }
    }
}

pub struct Transform {
    transformation: Transformation,
    pub translation: Translation,
}

impl Transform {
    pub fn orient(vector: Point, orientation: Orientation) -> Transform {
        Transform {
            transformation: Transformation::Orientation(orientation),
            translation: Translation::new(vector),
        }
    }

    pub fn rotate(vector: Point, angle: i32) -> Transform {
        Transform {
            transformation: Transformation::Rotation(
                Rotation::new(angle)
            ),
            translation: Translation::new(vector),
        }
    }

    pub fn shear2(vector: Point, hskew: i32, vskew: i32) -> Transform {
        Transform {
            transformation: Transformation::Shear2(
                Shear::new(Direction::Horizontal, hskew),
                Shear::new(Direction::Vertical, vskew),
            ),
            translation: Translation::new(vector),
        }
    }

    pub fn transform(&self, point: Point, center: Point) -> Point {
        let point = self.transformation.transform(point, center);
        let point = self.translation.translate(point, center);

        point
    }
}
