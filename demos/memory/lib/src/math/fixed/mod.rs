#[cfg(feature = "std")]
pub mod display;
pub mod ops;
pub mod trig;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fixed(pub i32);

impl Fixed {
    pub const PI: Fixed = Fixed(205887 << 1);
    pub const ZERO: Fixed = Fixed(0);
    const PI_HALF: Fixed = Fixed::PI.wrapping_div(Fixed::new(2));
    pub const PRECISION: u32 = 17;

    #[inline(always)]
    pub const fn new(v: i32) -> Fixed {
        Fixed(v.wrapping_shl(Fixed::PRECISION))
    }
    
    #[inline(always)]
    pub const fn to_i32(&self) -> i32 {
        self.0.wrapping_shr(Fixed::PRECISION)
    }

    #[inline(always)]
    pub const fn le(&self, rhs: Fixed) -> bool {
        self.0 <= rhs.0
    }

    #[inline(always)]
    pub const fn lt(&self, rhs: Fixed) -> bool {
        self.0 < rhs.0
    }

    #[inline(always)]
    pub const fn ge(&self, rhs: Fixed) -> bool {
        self.0 >= rhs.0
    }
    
    #[inline(always)]
    pub const fn gt(&self, rhs: Fixed) -> bool {
        self.0 > rhs.0
    }
    
    #[inline(always)]
    pub const fn round(&self) -> Fixed {
        Fixed::new((self.0.wrapping_shr(Fixed::PRECISION - 1) + 1).wrapping_shr(1)) 
    }
    
    #[inline(always)]
    pub const fn floor(&self) -> Fixed {
        Fixed::new(self.0.wrapping_shr(Fixed::PRECISION)) 
    }
   
    #[inline(always)]
    pub const fn abs(&self) -> Fixed {
        Fixed(self.0.abs())
    }

    pub const fn powi(&self, mut n: i32) -> Fixed {
        let mut x = *self;
        if n < 0 {
            n = -n;
            x = Fixed::new(1).wrapping_div(x);
        } else if n == 0 {
            return Fixed::new(1);
        }

        let mut y = Fixed::new(1);
        while n > 1 {
            if n % 2 > 0 {
                y = x.wrapping_mul(y);
                n -= 1;
            }
            x = x.wrapping_mul(x);
            n /= 2;
        }

        x.wrapping_mul(y)
    }

}

impl From<i32> for Fixed {
    fn from(value: i32) -> Self {
        Fixed(value.wrapping_shl(Fixed::PRECISION))
    }
}

impl From<i8> for Fixed {
    fn from(value: i8) -> Self {
        value as i32 * Fixed::PI / Fixed::new(256)
    }
}

impl From<Fixed> for i32 {
    fn from(value: Fixed) -> Self {
        value.0.wrapping_shr(Fixed::PRECISION)
    }
}
