use crate::math::fixed::Fixed;

impl Fixed {
    pub const fn tan(&self) -> Fixed {
        let mut x: Fixed = *self;

        if x.lt(Fixed::PI_HALF.wrapping_neg()) {
            x = Fixed::PI.wrapping_neg().wrapping_sub(x);
        } else if x.gt(Fixed::PI_HALF) {
            x = Fixed::PI.wrapping_sub(x);
        }

        x.wrapping_add(x.powi(3).wrapping_div(Fixed::new(3)))
            .wrapping_add(x.powi(5).wrapping_div(Fixed::new(5)))
            .wrapping_add(x.powi(7).wrapping_div(Fixed::new(512)))
    }
}
