use std::fmt::Write as _;

use crate::palettes::{ColorPalette, PaletteLut};

use super::{perceived_luminance, quantize_term_rgb, FramePresenter, Framebuffer, Pixel};

const WEIGHT_TERM_ASPECT: f32 = 1.02;
const WEIGHT_SVG_ASPECT: f32 = 1.0;

/// Renders rasterized frames as 2-digit neural tensor weight tiles (`00..99`) shaded via a `PaletteLut`.
pub struct WeightsPresenter {
    palette_name: &'static str,
    canvas_hex: &'static str,
    light_stroke: bool,
    lut: PaletteLut,
    use_color: bool,
}

impl WeightsPresenter {
    /// Creates a weights presenter backed by a precomputed 256-entry RGB lookup table for `palette`.
    pub fn new(palette: &dyn ColorPalette, use_color: bool) -> Self {
        Self {
            palette_name: palette.display_name(),
            canvas_hex: palette.canvas_hex(),
            light_stroke: palette.needs_light_stroke(),
            lut: PaletteLut::from_palette(palette),
            use_color,
        }
    }

    /// Checks whether two weight tiles produce identical terminal output under the active LUT.
    #[inline]
    fn cells_equal(&self, a: Pixel, b: Pixel) -> bool {
        if !a.filled && !b.filled {
            return true;
        }
        if a.filled != b.filled || a.weight != b.weight {
            return false;
        }
        !self.use_color
            || quantize_term_rgb(self.lut.sample(a.luma))
                == quantize_term_rgb(self.lut.sample(b.luma))
    }
}

impl FramePresenter for WeightsPresenter {
    /// Returns the human-readable weights mode label including the active palette name.
    fn mode_label(&self) -> String {
        if self.use_color {
            format!("Weights {}", self.palette_name)
        } else {
            String::from("Weights Mono")
        }
    }

    /// Returns the square-tile aspect ratio for terminal or SVG export.
    fn aspect_ratio(&self, is_image_export: bool) -> f32 {
        if is_image_export {
            WEIGHT_SVG_ASPECT
        } else {
            WEIGHT_TERM_ASPECT
        }
    }

    /// Computes framebuffer dimensions allocating 2 terminal columns per weight tile.
    fn terminal_grid_dims(&self, term_w: usize, term_h: usize) -> (usize, usize) {
        ((term_w / 2).max(12), term_h.saturating_sub(1).max(10))
    }

    /// Returns the default static snapshot resolution for weight-matrix mode.
    fn default_snapshot_size(&self, _is_svg_export: bool) -> (usize, usize) {
        (96, 96)
    }

    /// Serializes the framebuffer as a 2-column-per-tile ANSI matrix with row-span diffing.
    fn format_terminal<'a>(&self, fb: &'a mut Framebuffer, status_line: Option<&str>) -> &'a str {
        fb.output_buf.clear();
        let interactive = status_line.is_some();
        let term_cols = fb.width * 2;

        if interactive {
            fb.output_buf.push_str("\x1b[?2026h");
            let mut last_bg: Option<(u8, u8, u8)> = None;

            for y in 0..fb.height {
                let row_start = y * fb.width;
                let (mut span_start, mut span_end) = (usize::MAX, 0usize);

                for x in 0..fb.width {
                    let cur = fb.pixels[row_start + x];
                    let dirty = if fb.has_prev_frame {
                        !self.cells_equal(cur, fb.prev_pixels[row_start + x])
                    } else {
                        cur.filled
                    };
                    if dirty {
                        span_start = span_start.min(x);
                        span_end = x;
                    }
                }

                if span_start == usize::MAX {
                    continue;
                }

                let _ = write!(fb.output_buf, "\x1b[{};{}H", y + 1, span_start * 2 + 1);
                for x in span_start..=span_end {
                    let px = fb.pixels[row_start + x];
                    if !px.filled {
                        if last_bg.is_some() {
                            fb.output_buf.push_str("\x1b[0m");
                            last_bg = None;
                        }
                        fb.output_buf.push_str("  ");
                        continue;
                    }

                    if self.use_color {
                        let bg = quantize_term_rgb(self.lut.sample(px.luma));
                        if last_bg != Some(bg) {
                            let fg = if perceived_luminance(bg) > 0.36 {
                                (14, 15, 18)
                            } else {
                                (245, 244, 240)
                            };
                            let _ = write!(
                                fb.output_buf,
                                "\x1b[48;2;{};{};{};38;2;{};{};{}m",
                                bg.0, bg.1, bg.2, fg.0, fg.1, fg.2
                            );
                            last_bg = Some(bg);
                        }
                    }
                    let _ = write!(fb.output_buf, "{:02}", px.weight);
                }
            }

            if last_bg.is_some() {
                fb.output_buf.push_str("\x1b[0m");
            }

            if !fb.has_prev_frame {
                if let Some(status) = status_line {
                    let truncated: String = status.chars().take(term_cols).collect();
                    let _ = write!(
                        fb.output_buf,
                        "\x1b[{};1H\x1b[38;2;150;150;160m{:<width$}\x1b[0m",
                        fb.height + 1,
                        truncated,
                        width = term_cols
                    );
                }
            }

            fb.output_buf.push_str("\x1b[?2026l");
            fb.commit_diff();
            return &fb.output_buf;
        }

        let mut last_bg: Option<(u8, u8, u8)> = None;
        for y in 0..fb.height {
            let row_start = y * fb.width;
            for x in 0..fb.width {
                let px = fb.pixels[row_start + x];
                if !px.filled {
                    if last_bg.is_some() {
                        fb.output_buf.push_str("\x1b[0m");
                        last_bg = None;
                    }
                    fb.output_buf.push_str("  ");
                    continue;
                }

                if self.use_color {
                    let bg = quantize_term_rgb(self.lut.sample(px.luma));
                    if last_bg != Some(bg) {
                        let fg = if perceived_luminance(bg) > 0.36 {
                            (14, 15, 18)
                        } else {
                            (245, 244, 240)
                        };
                        let _ = write!(
                            fb.output_buf,
                            "\x1b[48;2;{};{};{};38;2;{};{};{}m",
                            bg.0, bg.1, bg.2, fg.0, fg.1, fg.2
                        );
                        last_bg = Some(bg);
                    }
                }
                let _ = write!(fb.output_buf, "{:02}", px.weight);
            }

            if last_bg.is_some() {
                fb.output_buf.push_str("\x1b[0m");
                last_bg = None;
            }
            if y + 1 < fb.height {
                fb.output_buf.push_str("\r\n");
            }
        }

        &fb.output_buf
    }

    /// Exports the current weight-matrix framebuffer as a self-contained crisp square-tile SVG.
    fn format_svg(&self, fb: &Framebuffer, transparent_bg: bool, crop_to_bounds: bool) -> String {
        let (x0, x1, y0, y1) = fb.filled_bounds(crop_to_bounds);
        let cols = (x1 - x0).max(1);
        let rows = (y1 - y0).max(1);

        let cell = 16.0_f32;
        let gap = 1.25_f32;
        let step = cell + gap;
        let pad = 8.0_f32;
        let svg_w = pad * 2.0 + (cols as f32) * step - gap;
        let svg_h = pad * 2.0 + (rows as f32) * step - gap;

        let mut svg = String::with_capacity(cols * rows * 110);
        let _ = write!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.1} {:.1}\" shape-rendering=\"geometricPrecision\">\n",
            svg_w, svg_h
        );
        if !transparent_bg {
            let _ = write!(
                svg,
                "  <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
                self.canvas_hex
            );
        }
        svg.push_str("  <g font-family=\"'JetBrains Mono', Consolas, monospace\" font-size=\"8.6\" font-weight=\"600\" text-anchor=\"middle\" dominant-baseline=\"central\">\n");

        for y in y0..y1 {
            let row = y * fb.width;
            let ry = pad + ((y - y0) as f32) * step;
            let ty = ry + cell * 0.52;
            for x in x0..x1 {
                let px = fb.pixels[row + x];
                if !px.filled {
                    continue;
                }
                let rx = pad + ((x - x0) as f32) * step;
                let tx = rx + cell * 0.5;
                let bg = self.lut.sample(px.luma);
                let fg = if perceived_luminance(bg) > 0.38 {
                    "#0E0F12"
                } else {
                    "#F5F4F0"
                };
                let stroke = if self.light_stroke && perceived_luminance(bg) > 0.80 {
                    " stroke=\"#C9D2EE\" stroke-width=\"0.6\""
                } else {
                    ""
                };
                let _ = write!(
                    svg,
                    "    <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"1\" fill=\"#{:02X}{:02X}{:02X}\"{}/>",
                    rx, ry, cell, cell, bg.0, bg.1, bg.2, stroke
                );
                let _ = write!(
                    svg,
                    "<text x=\"{:.1}\" y=\"{:.1}\" fill=\"{}\">{:02}</text>\n",
                    tx, ty, fg, px.weight
                );
            }
        }

        svg.push_str("  </g>\n</svg>\n");
        svg
    }
}
