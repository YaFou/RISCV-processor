use crate::math::fixed::Fixed;

type TanValue = u8;
const TAN_SIZE: usize = 32;
pub const TAN_MAX: i32 = TanValue::MAX as i32;
const TAN_LUT: [TanValue; TAN_SIZE + 1] = {
    let mut tan = [0; TAN_SIZE + 1];

    let mut i = 0;
    while i < TAN_SIZE + 1 {
        let x = Fixed::new(i as i32)
            .wrapping_div(Fixed::new(TAN_SIZE as i32))
            .wrapping_mul(Fixed::PI)
            .wrapping_div(Fixed::new(4));
        let y = x.tan()
            .wrapping_mul(Fixed::new(TAN_MAX + 1))
            .round()
            .to_i32();
        
        tan[i] = if y < -TAN_MAX {
            - TAN_MAX as TanValue
        } else if y > TAN_MAX {
            TAN_MAX as TanValue
        } else {
            y as TanValue
        };

        i += 1;
    }

    tan
};

pub const fn tan(x: i32) -> i32 {
    if x < 0 {
        return - tan(-x);
    }
    let x = (x as usize) % (4 * TAN_SIZE);
    
    if x >= 3 * TAN_SIZE {
        return - (TAN_LUT[4 * TAN_SIZE - x] as i32);
    }

    if x >= TAN_SIZE {
        return 0;
    }

    TAN_LUT[x] as i32
}
