use std::fmt::Write as _;

use super::{quantize_term_rgb, FramePresenter, Framebuffer, Pixel};

const ASCII_CHAR_ASPECT: f32 = 2.05;

/// Renders rasterized frames as shaded ASCII characters with optional TrueColor ANSI output.
pub struct AsciiPresenter {
    use_color: bool,
}

impl AsciiPresenter {
    /// Creates a new ASCII presenter with configurable TrueColor support.
    pub fn new(use_color: bool) -> Self {
        Self { use_color }
    }
}

/// Checks whether two ASCII cells produce identical terminal output under the active color setting.
#[inline]
fn ascii_cells_equal(a: Pixel, b: Pixel, use_color: bool) -> bool {
    if !a.filled && !b.filled {
        return true;
    }
    if a.filled != b.filled || a.ch != b.ch {
        return false;
    }
    !use_color || quantize_term_rgb(a.rgb) == quantize_term_rgb(b.rgb)
}

impl FramePresenter for AsciiPresenter {
    /// Returns the human-readable ASCII mode label.
    fn mode_label(&self) -> String {
        if self.use_color {
            String::from("ASCII TrueColor")
        } else {
            String::from("Pure ASCII")
        }
    }

    /// Returns the character cell aspect ratio for classic 1-column ASCII output.
    fn aspect_ratio(&self, _is_image_export: bool) -> f32 {
        ASCII_CHAR_ASPECT
    }

    /// Computes framebuffer dimensions matching 1 terminal column per character cell.
    fn terminal_grid_dims(&self, term_w: usize, term_h: usize) -> (usize, usize) {
        (term_w.max(20), term_h.saturating_sub(1).max(10))
    }

    /// Returns the default static snapshot resolution for ASCII mode.
    fn default_snapshot_size(&self, _is_svg_export: bool) -> (usize, usize) {
        (140, 56)
    }

    /// Serializes the framebuffer as ASCII/ANSI text, diffing dirty row spans in interactive mode.
    fn format_terminal<'a>(&self, fb: &'a mut Framebuffer, status_line: Option<&str>) -> &'a str {
        fb.output_buf.clear();
        let interactive = status_line.is_some();

        if interactive {
            fb.output_buf.push_str("\x1b[?2026h");
            let mut last_rgb: Option<(u8, u8, u8)> = None;

            for y in 0..fb.height {
                let row_start = y * fb.width;
                let (mut span_start, mut span_end) = (usize::MAX, 0usize);

                for x in 0..fb.width {
                    let cur = fb.pixels[row_start + x];
                    let dirty = if fb.has_prev_frame {
                        !ascii_cells_equal(cur, fb.prev_pixels[row_start + x], self.use_color)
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

                let _ = write!(fb.output_buf, "\x1b[{};{}H", y + 1, span_start + 1);
                for x in span_start..=span_end {
                    let px = fb.pixels[row_start + x];
                    if !px.filled {
                        fb.output_buf.push(' ');
                        continue;
                    }
                    if self.use_color {
                        let qrgb = quantize_term_rgb(px.rgb);
                        if last_rgb != Some(qrgb) {
                            let _ = write!(
                                fb.output_buf,
                                "\x1b[38;2;{};{};{}m",
                                qrgb.0, qrgb.1, qrgb.2
                            );
                            last_rgb = Some(qrgb);
                        }
                    }
                    fb.output_buf.push(px.ch as char);
                }
            }

            if self.use_color && last_rgb.is_some() {
                fb.output_buf.push_str("\x1b[0m");
            }

            if !fb.has_prev_frame {
                if let Some(status) = status_line {
                    let truncated: String = status.chars().take(fb.width).collect();
                    let _ = write!(
                        fb.output_buf,
                        "\x1b[{};1H\x1b[38;2;150;150;160m{:<width$}\x1b[0m",
                        fb.height + 1,
                        truncated,
                        width = fb.width
                    );
                }
            }

            fb.output_buf.push_str("\x1b[?2026l");
            fb.commit_diff();
            return &fb.output_buf;
        }

        let mut last_rgb: Option<(u8, u8, u8)> = None;
        for y in 0..fb.height {
            let row_start = y * fb.width;
            for x in 0..fb.width {
                let px = fb.pixels[row_start + x];
                if !px.filled {
                    fb.output_buf.push(' ');
                    continue;
                }
                if self.use_color {
                    let qrgb = quantize_term_rgb(px.rgb);
                    if last_rgb != Some(qrgb) {
                        let _ = write!(
                            fb.output_buf,
                            "\x1b[38;2;{};{};{}m",
                            qrgb.0, qrgb.1, qrgb.2
                        );
                        last_rgb = Some(qrgb);
                    }
                }
                fb.output_buf.push(px.ch as char);
            }

            if self.use_color && last_rgb.is_some() {
                fb.output_buf.push_str("\x1b[0m");
                last_rgb = None;
            }
            if y + 1 < fb.height {
                fb.output_buf.push_str("\r\n");
            }
        }

        &fb.output_buf
    }

    /// Exports the framebuffer as a self-contained monospace ASCII art SVG.
    fn format_svg(&self, fb: &Framebuffer, transparent_bg: bool, crop_to_bounds: bool) -> String {
        let (x0, x1, y0, y1) = fb.filled_bounds(crop_to_bounds);
        let cols = (x1 - x0).max(1);
        let rows = (y1 - y0).max(1);

        let cell_w = 8.0_f32;
        let cell_h = cell_w * ASCII_CHAR_ASPECT;
        let pad = 12.0_f32;
        let svg_w = pad * 2.0 + (cols as f32) * cell_w;
        let svg_h = pad * 2.0 + (rows as f32) * cell_h;

        let mut svg = String::with_capacity(cols * rows * 40);
        let _ = write!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.1} {:.1}\" shape-rendering=\"geometricPrecision\">\n",
            svg_w, svg_h
        );
        if !transparent_bg {
            svg.push_str("  <rect width=\"100%\" height=\"100%\" fill=\"#0E1015\"/>\n");
        }
        svg.push_str(
            "  <g font-family=\"'JetBrains Mono', Consolas, 'Courier New', monospace\" font-size=\"13.5\" font-weight=\"600\" text-anchor=\"middle\" dominant-baseline=\"central\">\n",
        );

        for y in y0..y1 {
            let row = y * fb.width;
            let ty = pad + ((y - y0) as f32 + 0.5) * cell_h;
            for x in x0..x1 {
                let px = fb.pixels[row + x];
                if !px.filled {
                    continue;
                }
                let ch = px.ch as char;
                if ch == ' ' {
                    continue;
                }
                let tx = pad + ((x - x0) as f32 + 0.5) * cell_w;
                let (r, g, b) = if self.use_color {
                    quantize_term_rgb(px.rgb)
                } else {
                    (230, 232, 236)
                };
                let _ = write!(
                    svg,
                    "    <text x=\"{:.1}\" y=\"{:.1}\" fill=\"#{:02X}{:02X}{:02X}\">",
                    tx, ty, r, g, b
                );
                match ch {
                    '&' => svg.push_str("&amp;"),
                    '<' => svg.push_str("&lt;"),
                    '>' => svg.push_str("&gt;"),
                    '"' => svg.push_str("&quot;"),
                    '\'' => svg.push_str("&#39;"),
                    _ => svg.push(ch),
                }
                svg.push_str("</text>\n");
            }
        }

        svg.push_str("  </g>\n</svg>\n");
        svg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies ASCII SVG export emits escaped monospace text nodes and honors transparency and color mode.
    #[test]
    fn ascii_svg_emits_escaped_characters_and_respects_color_and_transparency() {
        let mut fb = Framebuffer::new(3, 1);
        fb.pixels[0] = Pixel {
            ch: b'@',
            rgb: (240, 128, 64),
            luma: 0.9,
            weight: 90,
            filled: true,
        };
        fb.pixels[1] = Pixel {
            ch: b'<',
            rgb: (16, 200, 32),
            luma: 0.5,
            weight: 50,
            filled: true,
        };

        let color_svg = AsciiPresenter::new(true).format_svg(&fb, false, true);
        assert!(color_svg.starts_with("<svg "));
        assert!(color_svg.contains("fill=\"#0E1015\""));
        assert!(color_svg.contains("fill=\"#F08040\">@</text>"));
        assert!(color_svg.contains("&lt;</text>"));

        let mono_transparent_svg = AsciiPresenter::new(false).format_svg(&fb, true, true);
        assert!(!mono_transparent_svg.contains("fill=\"#0E1015\""));
        assert!(mono_transparent_svg.contains("fill=\"#E6E8EC\">@</text>"));
    }
}
