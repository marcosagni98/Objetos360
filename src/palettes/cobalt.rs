use super::ColorPalette;

const COBALT_STOPS: &[(f32, (f32, f32, f32))] = &[
    (0.00, (17.0, 28.0, 89.0)),
    (0.26, (43.0, 76.0, 230.0)),
    (0.54, (110.0, 135.0, 238.0)),
    (0.80, (181.0, 196.0, 247.0)),
    (1.00, (236.0, 239.0, 249.0)),
];

/// Monochrome Research Blue color ramp on Alabastro (`#F5F4F0`): deep navy -> cobalt -> ice blue.
pub struct CobaltPalette;

impl ColorPalette for CobaltPalette {
    /// Returns the primary CLI identifier for the cobalt palette.
    fn id(&self) -> &'static str {
        "cobalt"
    }

    /// Returns accepted CLI aliases for the cobalt palette.
    fn aliases(&self) -> &'static [&'static str] {
        &["light", "blue", "azul", "alabaster"]
    }

    /// Returns the human-readable palette name shown in the status bar.
    fn display_name(&self) -> &'static str {
        "Cobalt"
    }

    /// Returns the light alabaster canvas hex color.
    fn canvas_hex(&self) -> &'static str {
        "#F5F4F0"
    }

    /// Returns the cobalt gradient control stops.
    fn stops(&self) -> &'static [(f32, (f32, f32, f32))] {
        COBALT_STOPS
    }

    /// Enables subtle tile outlines for very light tiles against the alabaster canvas.
    fn needs_light_stroke(&self) -> bool {
        true
    }
}
