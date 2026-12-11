pub type Vec3 = [f32; 3];

pub fn add(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub fn mul(a: Vec3, k: f32) -> Vec3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

pub fn mul_each(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] * b[0], a[1] * b[1], a[2] * b[2]]
}

pub fn dot(a: Vec3, b: Vec3) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub fn cross(a: Vec3, b: Vec3) -> Vec3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

pub fn length(a: Vec3) -> f32 {
    dot(a, a).sqrt()
}

pub fn normalize(a: Vec3) -> Option<Vec3> {
    let len = length(a);
    (len > 1e-12).then(|| mul(a, 1.0 / len))
}

pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

pub fn smoothstep(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl Quat {
    pub const IDENTITY: Quat = Quat { x: 0.0, y: 0.0, z: 0.0, w: 1.0 };

    pub fn from_xyzw(q: [f32; 4]) -> Self {
        Self { x: q[0], y: q[1], z: q[2], w: q[3] }
    }

    pub fn from_axis_angle(axis: Vec3, radians: f32) -> Self {
        let (s, c) = (radians * 0.5).sin_cos();
        Self { x: axis[0] * s, y: axis[1] * s, z: axis[2] * s, w: c }
    }

    pub fn from_euler_xyz_degrees(degrees: Vec3) -> Self {
        if degrees.map(f32::to_bits) == [0; 3] {
            return Self::IDENTITY;
        }
        let x = Self::from_axis_angle([1.0, 0.0, 0.0], degrees[0].to_radians());
        let y = Self::from_axis_angle([0.0, 1.0, 0.0], degrees[1].to_radians());
        let z = Self::from_axis_angle([0.0, 0.0, 1.0], degrees[2].to_radians());
        x.mul(y).mul(z)
    }

    pub fn from_to(from: Vec3, to: Vec3) -> Self {
        let d = dot(from, to);
        if d < -0.999_999 {
            let axis = normalize(cross([1.0, 0.0, 0.0], from))
                .or_else(|| normalize(cross([0.0, 1.0, 0.0], from)))
                .unwrap_or([0.0, 0.0, 1.0]);
            return Self::from_axis_angle(axis, std::f32::consts::PI);
        }
        let c = cross(from, to);
        Self { x: c[0], y: c[1], z: c[2], w: 1.0 + d }.normalized()
    }

    pub fn normalized(self) -> Self {
        let len = (self.x * self.x + self.y * self.y + self.z * self.z + self.w * self.w).sqrt();
        if len < 1e-12 {
            return Self::IDENTITY;
        }
        Self { x: self.x / len, y: self.y / len, z: self.z / len, w: self.w / len }
    }

    pub fn mul(self, o: Self) -> Self {
        Self {
            x: self.w * o.x + self.x * o.w + self.y * o.z - self.z * o.y,
            y: self.w * o.y - self.x * o.z + self.y * o.w + self.z * o.x,
            z: self.w * o.z + self.x * o.y - self.y * o.x + self.z * o.w,
            w: self.w * o.w - self.x * o.x - self.y * o.y - self.z * o.z,
        }
    }

    pub fn rotate(self, v: Vec3) -> Vec3 {
        let u = [self.x, self.y, self.z];
        let t = mul(cross(u, v), 2.0);
        add(add(v, mul(t, self.w)), cross(u, t))
    }

    pub fn matrix3(self) -> [Vec3; 3] {
        let Self { x, y, z, w } = self;
        [
            [1.0 - 2.0 * (y * y + z * z), 2.0 * (x * y + z * w), 2.0 * (x * z - y * w)],
            [2.0 * (x * y - z * w), 1.0 - 2.0 * (x * x + z * z), 2.0 * (y * z + x * w)],
            [2.0 * (x * z + y * w), 2.0 * (y * z - x * w), 1.0 - 2.0 * (x * x + y * y)],
        ]
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mat4(pub [f32; 16]);

impl Mat4 {
    pub const IDENTITY: Mat4 = Mat4([
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 1.0, 0.0, //
        0.0, 0.0, 0.0, 1.0,
    ]);

    pub fn from_trs(t: Vec3, r: Quat, s: Vec3) -> Self {
        let [c0, c1, c2] = r.matrix3();
        let (c0, c1, c2) = (mul(c0, s[0]), mul(c1, s[1]), mul(c2, s[2]));
        Mat4([
            c0[0], c0[1], c0[2], 0.0, //
            c1[0], c1[1], c1[2], 0.0, //
            c2[0], c2[1], c2[2], 0.0, //
            t[0], t[1], t[2], 1.0,
        ])
    }

    pub fn mul(&self, o: &Mat4) -> Mat4 {
        let (a, b) = (&self.0, &o.0);
        Mat4(std::array::from_fn(|i| {
            let (col, row) = (i / 4 * 4, i % 4);
            a[row] * b[col] + a[4 + row] * b[col + 1] + a[8 + row] * b[col + 2] + a[12 + row] * b[col + 3]
        }))
    }

    pub fn transform_point(&self, p: Vec3) -> Vec3 {
        let m = &self.0;
        [
            m[0] * p[0] + m[4] * p[1] + m[8] * p[2] + m[12],
            m[1] * p[0] + m[5] * p[1] + m[9] * p[2] + m[13],
            m[2] * p[0] + m[6] * p[1] + m[10] * p[2] + m[14],
        ]
    }

    pub fn translation(&self) -> Vec3 {
        [self.0[12], self.0[13], self.0[14]]
    }

    pub fn inverse_affine(&self) -> Mat4 {
        let m = &self.0;
        let (a, b, c) = ([m[0], m[1], m[2]], [m[4], m[5], m[6]], [m[8], m[9], m[10]]);
        let r0 = cross(b, c);
        let r1 = cross(c, a);
        let r2 = cross(a, b);
        let det = dot(a, r0);
        if det.abs() < 1e-20 {
            return Mat4::IDENTITY;
        }
        let inv = 1.0 / det;
        let (r0, r1, r2) = (mul(r0, inv), mul(r1, inv), mul(r2, inv));
        let t = self.translation();
        Mat4([
            r0[0], r1[0], r2[0], 0.0, //
            r0[1], r1[1], r2[1], 0.0, //
            r0[2], r1[2], r2[2], 0.0, //
            -dot(r0, t), -dot(r1, t), -dot(r2, t), 1.0,
        ])
    }
}
