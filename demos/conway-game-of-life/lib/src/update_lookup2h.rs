use crate::State;
use crate::util::get_cell;
use crate::util::neightbours;
use crate::util::u128_from_u32s;
use crate::util::u128_to_u32s;

const LOOKUP: [u8; 4096] = generate_lookup2h();

const fn generate_lookup2h() -> [u8; 4096] {
    let mut lookup = [0; 4096];
    
    let mut n = 0;
    while n < 4096 {
        let mut v = 0;
        
        if get_cell::<4>(1, 1, n) {
            if neightbours::<4, 1, 1>(n) == 2 || neightbours::<4, 1, 1>(n) == 3 {
                v |= 1;
            }
        } else if neightbours::<4, 1, 1>(n) == 3 {
            v |= 1;
        }
        
        if get_cell::<4>(2, 1, n) {
            if neightbours::<4, 2, 1>(n) == 2 || neightbours::<4, 2, 1>(n) == 3 {
                v |= 2;
            }
        } else if neightbours::<4, 2, 1>(n) == 3 {
            v |= 2;
        }

        lookup[n as usize] = v;
        
        n += 1;
    }

    lookup
}

impl State {
    pub fn update_lookup2h(&mut self) {
        let first = self.cells[0];
        let mut prev = self.cells[159];
        for i in (0..158).step_by(2) {
            (prev, (self.cells[i], self.cells[i + 1])) = (self.cells[i + 1], update_2cols(prev, self.cells[i], self.cells[i+1], self.cells[i + 2]));
        }
        (self.cells[158], self.cells[159]) = update_2cols(prev, self.cells[158], self.cells[159], first);
    }
}

fn update_2cols(prv: u128, cur1: u128, cur2: u128, nxt: u128) -> (u128, u128) {
    let prv = u128_to_u32s(prv);
    let cur1 = u128_to_u32s(cur1);
    let cur2 = u128_to_u32s(cur2);
    let nxt = u128_to_u32s(nxt);
    let mut out1 = [0u32; 4];
    let mut out2 = [0u32; 4];

    let mut sib = {
           ((prv[3] & (1 << 22) > 0) as u32)
        + (((cur1[3] & (1 << 22) > 0) as u32) << 1)
        + (((cur2[3] & (1 << 22) > 0) as u32) << 2)
        + (((nxt[3] & (1 << 22) > 0) as u32) << 3)
        + (((prv[3] & (1 << 23) > 0) as u32) << 4)
        + (((cur1[3] & (1 << 23) > 0) as u32) << 5)
        + (((cur2[3] & (1 << 23) > 0) as u32) << 6)
        + (((nxt[3] & (1 << 23) > 0) as u32) << 7)
        + (((prv[0] & 1 > 0) as u32) << 8)
        + (((cur1[0] & 1 > 0) as u32) << 9)
        + (((cur2[0] & 1 > 0) as u32) << 10)
        + (((nxt[0] & 1 > 0) as u32) << 11)
    };

    out2[3] = ((LOOKUP[sib as usize] as u32) / 2) << 23;
    out1[3] = ((LOOKUP[sib as usize] as u32) % 2) << 23;

    for i in 0..3 {
        for j in 1..32 {
            sib = {
                sib.wrapping_shr(4)
                + (((prv[i] & (1 << j) > 0) as u32) << 8)
                + (((cur1[i] & (1 << j) > 0) as u32) << 9)
                + (((cur2[i] & (1 << j) > 0) as u32) << 10)
                + (((nxt[i] & (1 << j) > 0) as u32) << 11)
            };
            out2[i] |= ((LOOKUP[sib as usize] as u32) / 2) << (j - 1);
            out1[i] |= ((LOOKUP[sib as usize] as u32) % 2) << (j - 1);
        }
        sib = {
            sib.wrapping_shr(4)
            + (((prv[i + 1] & 1 > 0) as u32) << 8)
            + (((cur1[i + 1] & 1 > 0) as u32) << 9)
            + (((cur2[i + 1] & 1 > 0) as u32) << 10)
            + (((nxt[i + 1] & 1 > 0) as u32) << 11)
        };
        out2[i] |= ((LOOKUP[sib as usize] as u32) / 2) << 31;
        out1[i] |= ((LOOKUP[sib as usize] as u32) % 2) << 31;
    }
    for j in 1..24 {
        sib = {
            sib.wrapping_shr(4)
            + (((prv[3] & (1 << j) > 0) as u32) << 8)
            + (((cur1[3] & (1 << j) > 0) as u32) << 9)
            + (((cur2[3] & (1 << j) > 0) as u32) << 10)
            + (((nxt[3] & (1 << j) > 0) as u32) << 11)
        };
        out2[3] |= ((LOOKUP[sib as usize] as u32) / 2) << (j - 1);
        out1[3] |= ((LOOKUP[sib as usize] as u32) % 2) << (j - 1);
    }

    (u128_from_u32s(out1), u128_from_u32s(out2))
}
