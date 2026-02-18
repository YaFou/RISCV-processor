use crate::math::fixed::Fixed;

impl Fixed {
    pub const fn checked_add(&self, rhs: Fixed) -> Option<Fixed> {
        if let Some(value) = self.0.checked_add(rhs.0) {
            Some(Fixed(value))
        } else {
            None
        }
    }

    pub const fn checked_neg(&self) -> Option<Fixed> {
        if let Some(value) = self.0.checked_neg() {
            Some(Fixed(value))
        } else {
            None
        }
    }

    pub const fn checked_sub(&self, rhs: Fixed) -> Option<Fixed> {
        if let Some(value) = self.0.checked_sub(rhs.0) {
            Some(Fixed(value))
        } else {
            None
        }
    }

    pub const fn checked_mul(&self, rhs: Fixed) -> Option<Fixed> {
        let value = (self.0 as i64 * rhs.0 as i64).wrapping_shr(Fixed::PRECISION); 
        if i32::MIN as i64 <= value && value <= i32::MAX as i64 {
            return Some(Fixed(value as i32));
        }
        None
    }

    pub const fn checked_div(&self, rhs: Fixed) -> Option<Fixed> {
        if let Some(value) = (self.0 as i64).wrapping_shl(Fixed::PRECISION).checked_div(rhs.0 as i64) {
            if i32::MIN as i64 <= value && value <= i32::MAX as i64 {
                return Some(Fixed(value as i32));
            }
        }
        None
    }
    
    pub const fn checked_rem(&self, rhs: Fixed) -> Option<Fixed> {
        if let Some(value) = self.0.checked_rem(rhs.0) {
            Some(Fixed(value))
        } else {
            None
        }
    }
}

#[cfg(feature = "std")]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mul() {
        assert_eq!(Fixed::new(1).checked_mul(Fixed::new(2)), Some(Fixed::new(2)));
        assert_eq!(Fixed::new(60).checked_mul(Fixed::new(3)), Some(Fixed::new(180)));
        assert_eq!(Fixed(1 << Fixed::PRECISION - 1).checked_mul(Fixed(1 << Fixed::PRECISION + 1)), Some(Fixed::new(1)));
        assert_eq!(Fixed(1 << Fixed::PRECISION - 5).checked_mul(Fixed(1 << Fixed::PRECISION + 5)), Some(Fixed::new(1)));
    }
    
    #[test]
    fn div() {
        assert_eq!(Fixed::new(2).checked_div(Fixed::new(1)), Some(Fixed::new(2)));
        assert_eq!(Fixed::new(2).checked_div(Fixed::new(-1)), Some(Fixed::new(-2)));
        assert_eq!(Fixed::new(60).checked_div(Fixed::new(3)), Some(Fixed::new(20)));
        assert_eq!(Fixed::new(-60).checked_div(Fixed::new(3)), Some(Fixed::new(-20)));
    }
}
