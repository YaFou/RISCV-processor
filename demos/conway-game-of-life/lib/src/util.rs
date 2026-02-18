pub const fn u128_to_u32s(n: u128) -> [u32; 4] {
    let b = n.to_le_bytes();
    [
        u32::from_le_bytes([b[ 0], b[ 1], b[ 2], b[ 3]]),
        u32::from_le_bytes([b[ 4], b[ 5], b[ 6], b[ 7]]),
        u32::from_le_bytes([b[ 8], b[ 9], b[10], b[11]]),
        u32::from_le_bytes([b[12], b[13], b[14], b[15]]),
    ]
}

pub const fn u128_from_u32s(n: [u32; 4]) -> u128 {
    let b = [
        n[0].to_le_bytes(),
        n[1].to_le_bytes(),
        n[2].to_le_bytes(),
        n[3].to_le_bytes(),
    ];
    u128::from_le_bytes([
        b[0][0], b[0][1], b[0][2], b[0][3],
        b[1][0], b[1][1], b[1][2], b[1][3],
        b[2][0], b[2][1], b[2][2], b[2][3],
        b[3][0], b[3][1], b[3][2], b[3][3],
    ])
}

pub const fn get_cell<const N: u32>(x: u32, y: u32, v: u32) -> bool {
    v & (1 << x + N * y) > 0
}

pub const fn neightbours<const N: u32, const X: u32, const Y: u32>(v: u32) -> u32 {
      get_cell::<N>(X-1, Y-1, v) as u32
    + get_cell::<N>(X-1, Y, v) as u32
    + get_cell::<N>(X-1, Y+1, v) as u32
    + get_cell::<N>(X, Y-1, v) as u32
    + get_cell::<N>(X, Y+1, v) as u32
    + get_cell::<N>(X+1, Y-1, v) as u32
    + get_cell::<N>(X+1, Y, v) as u32
    + get_cell::<N>(X+1, Y+1, v) as u32
}
