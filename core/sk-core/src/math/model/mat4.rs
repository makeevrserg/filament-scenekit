use std::ops::Mul;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub const IDENTITY: Self = Self([
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ]);
}

impl Mul for Mat4 {
    type Output = Self;

    fn mul(self, other: Self) -> Self {
        let left = &self.0;
        let right = &other.0;
        Self(std::array::from_fn(|index| {
            let col = index / 4 * 4;
            let row = index % 4;
            left[row] * right[col]
                + left[4 + row] * right[col + 1]
                + left[8 + row] * right[col + 2]
                + left[12 + row] * right[col + 3]
        }))
    }
}
