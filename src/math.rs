/// Represents a 3D Euclidean vector with single-precision components.
#[derive(Clone, Copy, Debug, Default)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    /// Creates a new 3D vector from scalar components.
    #[inline]
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }

    /// Computes the component-wise sum of two vectors.
    #[inline]
    pub fn add(self, other: Self) -> Self {
        Self::new(self.x + other.x, self.y + other.y, self.z + other.z)
    }

    /// Computes the component-wise difference of two vectors.
    #[inline]
    pub fn sub(self, other: Self) -> Self {
        Self::new(self.x - other.x, self.y - other.y, self.z - other.z)
    }

    /// Scales the vector uniformly by a scalar factor.
    #[inline]
    pub fn scale(self, s: f32) -> Self {
        Self::new(self.x * s, self.y * s, self.z * s)
    }

    /// Computes the dot product with another vector.
    #[inline]
    pub fn dot(self, other: Self) -> f32 {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    /// Computes the cross product with another vector.
    #[inline]
    pub fn cross(self, other: Self) -> Self {
        Self::new(
            self.y * other.z - self.z * other.y,
            self.z * other.x - self.x * other.z,
            self.x * other.y - self.y * other.x,
        )
    }

    /// Returns the Euclidean magnitude of the vector.
    #[inline]
    pub fn length(self) -> f32 {
        self.dot(self).sqrt()
    }

    /// Returns a unit-length copy of the vector, or a fallback up vector if degenerate.
    #[inline]
    pub fn normalize(self) -> Self {
        let len = self.length();
        if len > 1e-6 {
            self.scale(1.0 / len)
        } else {
            Self::new(0.0, 1.0, 0.0)
        }
    }

    /// Rotates the vector around the Y axis by precomputed sine and cosine values.
    #[inline]
    pub fn rotate_y(self, sin_a: f32, cos_a: f32) -> Self {
        Self::new(
            self.x * cos_a + self.z * sin_a,
            self.y,
            -self.x * sin_a + self.z * cos_a,
        )
    }

    /// Rotates the vector around the X axis by precomputed sine and cosine values.
    #[inline]
    pub fn rotate_x(self, sin_a: f32, cos_a: f32) -> Self {
        Self::new(
            self.x,
            self.y * cos_a - self.z * sin_a,
            self.y * sin_a + self.z * cos_a,
        )
    }

    /// Rotates the vector around the Z axis by precomputed sine and cosine values.
    #[inline]
    pub fn rotate_z(self, sin_a: f32, cos_a: f32) -> Self {
        Self::new(
            self.x * cos_a - self.y * sin_a,
            self.x * sin_a + self.y * cos_a,
            self.z,
        )
    }
}

/// Computes a smooth minimum (organic union) between two signed distances.
#[inline]
pub fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 + 0.5 * (b - a) / k).clamp(0.0, 1.0);
    b * (1.0 - h) + a * h - k * h * (1.0 - h)
}

/// Computes a smooth subtraction of distance `b` from distance `a`.
#[inline]
pub fn ssub(a: f32, b: f32, k: f32) -> f32 {
    let h = (0.5 - 0.5 * (a + b) / k).clamp(0.0, 1.0);
    a * (1.0 - h) + (-b) * h + k * h * (1.0 - h)
}

/// Evaluates the signed distance from point `p` to an axis-aligned ellipsoid centered at `center`.
#[inline]
pub fn sd_ellipsoid(p: Vec3, center: Vec3, radii: Vec3) -> f32 {
    let q = p.sub(center);
    let k0 = Vec3::new(q.x / radii.x, q.y / radii.y, q.z / radii.z).length();
    if k0 < 1e-6 {
        return -radii.x.min(radii.y).min(radii.z);
    }
    let k1 = Vec3::new(
        q.x / (radii.x * radii.x),
        q.y / (radii.y * radii.y),
        q.z / (radii.z * radii.z),
    )
    .length();
    k0 * (k0 - 1.0) / k1
}

/// Evaluates the signed distance from point `p` to a tapered round cone segment from `a` to `b`.
#[inline]
pub fn sd_round_cone(p: Vec3, a: Vec3, b: Vec3, r1: f32, r2: f32) -> f32 {
    let ba = b.sub(a);
    let l2 = ba.dot(ba);
    let rr = r1 - r2;
    let a2 = l2 - rr * rr;
    let il2 = 1.0 / l2;

    let pa = p.sub(a);
    let y = pa.dot(ba);
    let z = y - l2;
    let x_vec = pa.scale(l2).sub(ba.scale(y));
    let x2 = x_vec.dot(x_vec);
    let y2 = y * y * l2;
    let z2 = z * z * l2;

    let k = rr.signum() * rr * rr * x2;
    if z.signum() * a2 * z2 > k {
        return (x2 + z2).sqrt() * il2 - r2;
    }
    if y.signum() * a2 * y2 < k {
        return (x2 + y2).sqrt() * il2 - r1;
    }
    ((x2 * a2 * il2).sqrt() + y * rr) * il2 - r1
}

/// Evaluates the signed distance from point `p` to a uniform-radius capsule segment from `a` to `b`.
#[inline]
pub fn sd_capsule(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let pa = p.sub(a);
    let ba = b.sub(a);
    let h = (pa.dot(ba) / ba.dot(ba)).clamp(0.0, 1.0);
    pa.sub(ba.scale(h)).length() - r
}
