use core::ops::{Add, Div, Mul};

use embedded_graphics::prelude::Point;

use super::fixed::Fixed;

pub trait Vector: Add<Self, Output = Self>
                + Mul<Fixed, Output = Self>
                + Div<Fixed, Output = Self>
                + Default
                + Clone
                + Sized {}

impl Vector for Point {}
impl Vector for isize {}

pub struct Bezier<'a, const N: usize, P: Vector> {
    points: [P; N],
    nck_table: &'a [usize; N],
}

impl<'a, const N: usize, P: Vector> Bezier<'a, N, P> {
    pub fn new<'c: 'a>(points: [P; N], table: &'c [usize; N]) -> Bezier<'a, N, P> {
        Bezier {
            points,
            nck_table: table,
        }
    }
    
    pub const fn nck_table() -> [usize; N] {
        let mut table = [1; N];
        
        let mut k = 1;
         while k < N {
            let mut i = 0;
            while i < k {
                table[k] *= N - i;
                i += 1;
            }
            
            let mut i = 1;
            while i <= k {
                table[k] /= i;
                i += 1;
            }

            k += 1;
        }

        table
    }

    fn fixed_value(&self, t: Fixed) -> P {
        let mut sum = P::default();
        
        for i in 0..N {
            sum = sum + self.points[i].clone() * (
                self.nck_table[i] as i32
                * t.powi(i as i32)
                * (Fixed::new(1) - t).powi((N - 1 - i) as i32)
            );
        }

        sum / Fixed::new(1)
    }

    pub fn value<const K: i32>(&self, t: i32) -> P {
        self.fixed_value(Fixed::new(t) / K)
    }
}
