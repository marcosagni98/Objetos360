use super::ColorPalette;

const THERMAL_STOPS: &[(f32, (f32, f32, f32))] = &[
    (0.00, (19.0, 24.0, 46.0)),
    (0.22, (36.0, 58.0, 150.0)),
    (0.42, (67.0, 97.0, 238.0)),
    (0.58, (158.0, 140.0, 230.0)),
    (0.72, (227.0, 129.0, 159.0)),
    (0.86, (232.0, 100.0, 75.0)),
    (1.00, (246.0, 220.0, 158.0)),
];

/// Thermal attention color ramp on Obsidiana (`#0E0F12`): navy -> blue -> lavender -> rose -> coral -> cream.
pub struct ThermalPalette;

impl ColorPalette for ThermalPalette {
    /// Returns the primary CLI identifier for the thermal palette.
    fn id(&self) -> &'static str {
        "thermal"
    }

    /// Returns accepted CLI aliases for the thermal palette.
    fn aliases(&self) -> &'static [&'static str] {
        &["dark", "calor", "coral", "obsidian"]
    }

    /// Returns the human-readable palette name shown in the status bar.
    fn display_name(&self) -> &'static str {
        "Thermal"
    }

    /// Returns the dark obsidian canvas hex color.
    fn canvas_hex(&self) -> &'static str {
        "#0E0F12"
    }

    /// Returns the thermal gradient control stops.
    fn stops(&self) -> &'static [(f32, (f32, f32, f32))] {
        THERMAL_STOPS
    }
}
