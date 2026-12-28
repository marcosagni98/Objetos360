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

#[cfg(test)]
mod tests {
    use super::*;
    use std::f32::consts::FRAC_PI_2;

    /// Verifies basic vector addition, subtraction, scaling, dot, and cross products.
    #[test]
    fn vector_arithmetic_and_products() {
        let a = Vec3::new(1.0, 2.0, 3.0);
        let b = Vec3::new(4.0, -5.0, 6.0);

        let sum = a.add(b);
        assert_eq!((sum.x, sum.y, sum.z), (5.0, -3.0, 9.0));

        let diff = a.sub(b);
        assert_eq!((diff.x, diff.y, diff.z), (-3.0, 7.0, -3.0));

        let scaled = a.scale(2.0);
        assert_eq!((scaled.x, scaled.y, scaled.z), (2.0, 4.0, 6.0));

        assert!((a.dot(b) - 12.0).abs() < 1e-6);

        let cross = Vec3::new(1.0, 0.0, 0.0).cross(Vec3::new(0.0, 1.0, 0.0));
        assert!((cross.x).abs() < 1e-6);
        assert!((cross.y).abs() < 1e-6);
        assert!((cross.z - 1.0).abs() < 1e-6);
    }

    /// Verifies normalization produces unit length and falls back safely on zero vectors.
    #[test]
    fn normalize_unit_and_zero_fallback() {
        let v = Vec3::new(3.0, 4.0, 0.0).normalize();
        assert!((v.length() - 1.0).abs() < 1e-6);
        assert!((v.x - 0.6).abs() < 1e-6);
        assert!((v.y - 0.8).abs() < 1e-6);

        let zero_norm = Vec3::default().normalize();
        assert_eq!((zero_norm.x, zero_norm.y, zero_norm.z), (0.0, 1.0, 0.0));
    }

    /// Verifies 90-degree rotations around X, Y, and Z axes preserve length and direction.
    #[test]
    fn axis_rotations_by_90_degrees() {
        let (sin_90, cos_90) = FRAC_PI_2.sin_cos();

        let ry = Vec3::new(1.0, 0.0, 0.0).rotate_y(sin_90, cos_90);
        assert!(ry.x.abs() < 1e-6 && ry.y.abs() < 1e-6 && (ry.z + 1.0).abs() < 1e-6);

        let rx = Vec3::new(0.0, 1.0, 0.0).rotate_x(sin_90, cos_90);
        assert!(rx.x.abs() < 1e-6 && rx.y.abs() < 1e-6 && (rx.z - 1.0).abs() < 1e-6);

        let rz = Vec3::new(1.0, 0.0, 0.0).rotate_z(sin_90, cos_90);
        assert!(rz.x.abs() < 1e-6 && (rz.y - 1.0).abs() < 1e-6 && rz.z.abs() < 1e-6);
    }
}
