use crate::math::Vec3;
use crate::mesh::Mesh;

/// Contract implemented by every procedural 3D ASCII sculpture registered in the CLI.
pub trait AsciiModel {
    /// Returns the primary CLI identifier used with `--model <id>`.
    fn id(&self) -> &'static str;

    /// Returns accepted CLI aliases (e.g., Spanish/English equivalents).
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }

    /// Returns the human-readable model title displayed in the terminal status bar.
    fn display_name(&self) -> &'static str;

    /// Returns the default X-axis pitch tilt in radians.
    fn default_tilt_x(&self) -> f32 {
        0.16
    }

    /// Returns the default projection scale factor for this sculpture.
    fn default_scale(&self) -> f32 {
        1.18
    }

    /// Builds the complete indexed triangle mesh for the sculpture.
    fn build_mesh(&self) -> Mesh;

    /// Applies optional per-part local animation (such as rotating windmill sails) before world rotation.
    #[inline]
    fn animate_part(
        &self,
        _part: u8,
        pos: Vec3,
        normal: Vec3,
        _elapsed_secs: f32,
        _part_speed: f32,
    ) -> (Vec3, Vec3) {
        (pos, normal)
    }
}
