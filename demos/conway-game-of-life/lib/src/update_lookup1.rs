use crate::State;
use crate::util::get_cell;
use crate::util::neightbours;
use crate::util::u128_from_u32s;
use crate::util::u128_to_u32s;

const LOOKUP: [u8; 512] = generate_lookup1();

const fn generate_lookup1() -> [u8; 512] {
    let mut lookup = [0; 512];
    
    let mut n = 0;
    while n < 512 {
        let mut v = 0;
        
        if get_cell::<3>(1, 1, n) {
            if neightbours::<3, 1, 1>(n) == 2 || neightbours::<3, 1, 1>(n) == 3 {
                v |= 1;
            }
        } else if neightbours::<3, 1, 1>(n) == 3 {
            v |= 1;
        }
        
        lookup[n as usize] = v;
        
        n += 1;
    }

    lookup
}


impl State {
    pub fn update_lookup1(&mut self) {
        let first = self.cells[0];
        let mut prev = self.cells[159];
        for i in 0..159 {
            (prev, self.cells[i]) = (self.cells[i], update_col(prev, self.cells[i], self.cells[i+1]));
        }
        self.cells[159] = update_col(prev, self.cells[159], first);
    }
}

fn update_col(prv: u128, cur: u128, nxt: u128) -> u128 {
    let prv = u128_to_u32s(prv);
    let cur = u128_to_u32s(cur);
    let nxt = u128_to_u32s(nxt);
    let mut out = [0u32; 4];

    let mut sib = {
           ((prv[3] & (1 << 22) > 0) as u32)
        + (((cur[3] & (1 << 22) > 0) as u32) << 1)
        + (((nxt[3] & (1 << 22) > 0) as u32) << 2)
        + (((prv[3] & (1 << 23) > 0) as u32) << 3)
        + (((cur[3] & (1 << 23) > 0) as u32) << 4)
        + (((nxt[3] & (1 << 23) > 0) as u32) << 5)
        + (((prv[0] & 1 > 0) as u32) << 6)
        + (((cur[0] & 1 > 0) as u32) << 7)
        + (((nxt[0] & 1 > 0) as u32) << 8)
    };

    out[3] = (LOOKUP[sib as usize] as u32) << 23;

    for i in 0..3 {
        for j in 1..32 {
            sib = {
                sib.wrapping_shr(3)
                + (((prv[i] & (1 << j) > 0) as u32) << 6)
                + (((cur[i] & (1 << j) > 0) as u32) << 7)
                + (((nxt[i] & (1 << j) > 0) as u32) << 8)
            };
            out[i] |= (LOOKUP[sib as usize] as u32) << (j - 1);
        }
        sib = {
            sib.wrapping_shr(3)
            + (((prv[i + 1] & 1 > 0) as u32) << 6)
            + (((cur[i + 1] & 1 > 0) as u32) << 7)
            + (((nxt[i + 1] & 1 > 0) as u32) << 8)
        };
        out[i] |= (LOOKUP[sib as usize] as u32) << 31;
    }
    for j in 1..24 {
        sib = {
            sib.wrapping_shr(3)
            + (((prv[3] & (1 << j) > 0) as u32) << 6)
            + (((cur[3] & (1 << j) > 0) as u32) << 7)
            + (((nxt[3] & (1 << j) > 0) as u32) << 8)
        };
        out[3] |= (LOOKUP[sib as usize] as u32) << (j - 1);
    }

    u128_from_u32s(out)
}

