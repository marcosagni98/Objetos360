pub mod cobalt;
pub mod thermal;

use cobalt::CobaltPalette;
use thermal::ThermalPalette;

/// Single control stop `(position, (r, g, b))` along a color gradient ramp.
pub type PaletteStop = (f32, (f32, f32, f32));

/// Defines a named color ramp used to shade scalar surface intensities in `[0, 1]`.
pub trait ColorPalette: Send + Sync {
    /// Returns the primary CLI identifier for this palette.
    fn id(&self) -> &'static str;

    /// Returns accepted CLI aliases for this palette.
    fn aliases(&self) -> &'static [&'static str] {
        &[]
    }

    /// Returns the human-readable palette title for the terminal status bar.
    fn display_name(&self) -> &'static str;

    /// Returns the default canvas background hex color for SVG export.
    fn canvas_hex(&self) -> &'static str;

    /// Returns ordered `(t, (r, g, b))` control stops spanning `[0.0, 1.0]`.
    fn stops(&self) -> &'static [PaletteStop];

    /// Returns whether high-luminance tiles should receive a subtle hairline border in SVG export.
    fn needs_light_stroke(&self) -> bool {
        false
    }

    /// Interpolates the palette color at normalized intensity `t` in `[0, 1]`.
    fn sample_rgb(&self, t: f32) -> (u8, u8, u8) {
        let stops = self.stops();
        let clamped = t.clamp(0.0, 1.0);
        for pair in stops.windows(2) {
            let (t0, c0) = pair[0];
            let (t1, c1) = pair[1];
            if clamped <= t1 {
                let f = ((clamped - t0) / (t1 - t0).max(1e-5)).clamp(0.0, 1.0);
                return (
                    (c0.0 + (c1.0 - c0.0) * f).round() as u8,
                    (c0.1 + (c1.1 - c0.1) * f).round() as u8,
                    (c0.2 + (c1.2 - c0.2) * f).round() as u8,
                );
            }
        }
        let last = stops[stops.len() - 1].1;
        (last.0 as u8, last.1 as u8, last.2 as u8)
    }
}

/// Precomputed 256-entry RGB lookup table eliminating per-pixel interpolation and virtual calls.
pub struct PaletteLut {
    entries: [(u8, u8, u8); 256],
}

impl PaletteLut {
    /// Samples any `ColorPalette` into a contiguous 256-entry lookup table.
    pub fn from_palette(palette: &dyn ColorPalette) -> Self {
        let mut entries = [(0u8, 0u8, 0u8); 256];
        for (i, slot) in entries.iter_mut().enumerate() {
            *slot = palette.sample_rgb((i as f32) / 255.0);
        }
        Self { entries }
    }

    /// Returns the precomputed RGB triplet for normalized intensity `t` in `[0, 1]` in O(1) time.
    #[inline]
    pub fn sample(&self, t: f32) -> (u8, u8, u8) {
        let idx = ((t.clamp(0.0, 1.0) * 255.0).round() as usize).min(255);
        self.entries[idx]
    }
}

/// Returns instances of all registered color palettes.
pub fn all_palettes() -> Vec<Box<dyn ColorPalette>> {
    vec![Box::new(ThermalPalette), Box::new(CobaltPalette)]
}

/// Resolves a registered palette by primary ID or alias (case-insensitive).
pub fn find_palette(query: &str) -> Option<Box<dyn ColorPalette>> {
    let needle = query.trim().to_ascii_lowercase();
    all_palettes()
        .into_iter()
        .find(|palette| palette.id() == needle || palette.aliases().iter().any(|&a| a == needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies palette lookup by primary ID, case-insensitivity, and unknown fallback.
    #[test]
    fn resolves_registered_palettes_case_insensitively() {
        assert_eq!(all_palettes().len(), 2);
        assert_eq!(find_palette("thermal").unwrap().id(), "thermal");
        assert_eq!(find_palette("  COBALT ").unwrap().id(), "cobalt");
        assert!(find_palette("nonexistent_palette").is_none());
    }

    /// Verifies the 256-entry LUT matches direct palette sampling and clamps out-of-range inputs.
    #[test]
    fn palette_lut_clamps_and_matches_direct_sampling() {
        let palette = ThermalPalette;
        let lut = PaletteLut::from_palette(&palette);

        assert_eq!(lut.sample(-0.5), palette.sample_rgb(0.0));
        assert_eq!(lut.sample(0.0), palette.sample_rgb(0.0));
        assert_eq!(lut.sample(1.0), palette.sample_rgb(1.0));
        assert_eq!(lut.sample(2.0), palette.sample_rgb(1.0));
    }
}
