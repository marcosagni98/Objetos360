use std::fmt::Write as _;

use super::{quantize_term_rgb, FramePresenter, Framebuffer, Pixel};

const SOLID_TERM_ASPECT: f32 = 1.025;
const SOLID_IMAGE_ASPECT: f32 = 1.0;

/// Renders rasterized frames as clean solid RGB surfaces using half-blocks (`▀`/`▄`), PNG, or SVG.
pub struct SolidPresenter;

impl SolidPresenter {
    /// Exports the framebuffer as an 8-bit RGBA byte buffer suitable for PNG encoding.
    pub fn format_rgba(fb: &Framebuffer, transparent_bg: bool) -> Vec<u8> {
        let mut rgba = Vec::with_capacity(fb.width * fb.height * 4);
        let bg = if transparent_bg {
            [0u8, 0u8, 0u8, 0u8]
        } else {
            [14u8, 15u8, 18u8, 255u8]
        };

        for px in &fb.pixels {
            if px.filled {
                rgba.extend_from_slice(&[px.rgb.0, px.rgb.1, px.rgb.2, 255]);
            } else {
                rgba.extend_from_slice(&bg);
            }
        }
        rgba
    }
}

/// Checks whether two solid half-block subpixels produce identical quantized terminal RGB output.
#[inline]
fn solid_pixels_equal(a: Pixel, b: Pixel) -> bool {
    if !a.filled && !b.filled {
        return true;
    }
    a.filled == b.filled && quantize_term_rgb(a.rgb) == quantize_term_rgb(b.rgb)
}

/// Emits one half-block (`▀`/`▄`) terminal cell with quantized TrueColor RGB and ANSI state caching.
#[inline]
fn emit_solid_cell(
    out: &mut String,
    top: Pixel,
    bot: Pixel,
    last_fg: &mut Option<(u8, u8, u8)>,
    last_bg: &mut Option<(u8, u8, u8)>,
) {
    match (top.filled, bot.filled) {
        (false, false) => {
            if last_fg.is_some() || last_bg.is_some() {
                out.push_str("\x1b[0m");
                *last_fg = None;
                *last_bg = None;
            }
            out.push(' ');
        }
        (true, true) => {
            let fg = quantize_term_rgb(top.rgb);
            let bg = quantize_term_rgb(bot.rgb);
            if *last_fg != Some(fg) || *last_bg != Some(bg) {
                let _ = write!(
                    out,
                    "\x1b[38;2;{};{};{};48;2;{};{};{}m",
                    fg.0, fg.1, fg.2, bg.0, bg.1, bg.2
                );
                *last_fg = Some(fg);
                *last_bg = Some(bg);
            }
            out.push('\u{2580}');
        }
        (true, false) => {
            let fg = quantize_term_rgb(top.rgb);
            if last_bg.is_some() {
                let _ = write!(out, "\x1b[0;38;2;{};{};{}m", fg.0, fg.1, fg.2);
                *last_bg = None;
                *last_fg = Some(fg);
            } else if *last_fg != Some(fg) {
                let _ = write!(out, "\x1b[38;2;{};{};{}m", fg.0, fg.1, fg.2);
                *last_fg = Some(fg);
            }
            out.push('\u{2580}');
        }
        (false, true) => {
            let fg = quantize_term_rgb(bot.rgb);
            if last_bg.is_some() {
                let _ = write!(out, "\x1b[0;38;2;{};{};{}m", fg.0, fg.1, fg.2);
                *last_bg = None;
                *last_fg = Some(fg);
            } else if *last_fg != Some(fg) {
                let _ = write!(out, "\x1b[38;2;{};{};{}m", fg.0, fg.1, fg.2);
                *last_fg = Some(fg);
            }
            out.push('\u{2584}');
        }
    }
}

impl FramePresenter for SolidPresenter {
    /// Returns the human-readable solid mode label.
    fn mode_label(&self) -> String {
        String::from("Solid RGB")
    }

    /// Returns the square-pixel aspect ratio for half-block terminal or image export.
    fn aspect_ratio(&self, is_image_export: bool) -> f32 {
        if is_image_export {
            SOLID_IMAGE_ASPECT
        } else {
            SOLID_TERM_ASPECT
        }
    }

    /// Doubles vertical resolution to pack two RGB pixels into each half-block terminal row.
    fn terminal_grid_dims(&self, term_w: usize, term_h: usize) -> (usize, usize) {
        (term_w.max(20), term_h.saturating_sub(1).max(10) * 2)
    }

    /// Returns the default static snapshot resolution for terminal or SVG solid output.
    fn default_snapshot_size(&self, is_svg_export: bool) -> (usize, usize) {
        if is_svg_export {
            (240, 240)
        } else {
            (140, 112)
        }
    }

    /// Serializes pairs of raster rows as half-block TrueColor pixels with dirty-span diffing.
    fn format_terminal<'a>(&self, fb: &'a mut Framebuffer, status_line: Option<&str>) -> &'a str {
        fb.output_buf.clear();
        let interactive = status_line.is_some();
        let mut last_fg: Option<(u8, u8, u8)> = None;
        let mut last_bg: Option<(u8, u8, u8)> = None;

        if interactive {
            fb.output_buf.push_str("\x1b[?2026h");
            let mut y = 0;
            let mut term_row = 0;

            while y < fb.height {
                let top_row = y * fb.width;
                let has_bot_row = y + 1 < fb.height;
                let bot_row = if has_bot_row { (y + 1) * fb.width } else { 0 };
                let (mut span_start, mut span_end) = (usize::MAX, 0usize);

                for x in 0..fb.width {
                    let top = fb.pixels[top_row + x];
                    let bot = if has_bot_row {
                        fb.pixels[bot_row + x]
                    } else {
                        Pixel::default()
                    };
                    let dirty = if fb.has_prev_frame {
                        let prev_top = fb.prev_pixels[top_row + x];
                        let prev_bot = if has_bot_row {
                            fb.prev_pixels[bot_row + x]
                        } else {
                            Pixel::default()
                        };
                        !solid_pixels_equal(top, prev_top) || !solid_pixels_equal(bot, prev_bot)
                    } else {
                        top.filled || bot.filled
                    };
                    if dirty {
                        span_start = span_start.min(x);
                        span_end = x;
                    }
                }

                if span_start != usize::MAX {
                    let _ = write!(fb.output_buf, "\x1b[{};{}H", term_row + 1, span_start + 1);
                    for x in span_start..=span_end {
                        let top = fb.pixels[top_row + x];
                        let bot = if has_bot_row {
                            fb.pixels[bot_row + x]
                        } else {
                            Pixel::default()
                        };
                        emit_solid_cell(
                            &mut fb.output_buf,
                            top,
                            bot,
                            &mut last_fg,
                            &mut last_bg,
                        );
                    }
                }

                y += 2;
                term_row += 1;
            }

            if last_fg.is_some() || last_bg.is_some() {
                fb.output_buf.push_str("\x1b[0m");
            }

            if !fb.has_prev_frame {
                if let Some(status) = status_line {
                    let truncated: String = status.chars().take(fb.width).collect();
                    let _ = write!(
                        fb.output_buf,
                        "\x1b[{};1H\x1b[38;2;150;150;160m{:<width$}\x1b[0m",
                        term_row + 1,
                        truncated,
                        width = fb.width
                    );
                }
            }

            fb.output_buf.push_str("\x1b[?2026l");
            fb.commit_diff();
            return &fb.output_buf;
        }

        let mut y = 0;
        while y < fb.height {
            let top_row = y * fb.width;
            let has_bot_row = y + 1 < fb.height;
            let bot_row = if has_bot_row { (y + 1) * fb.width } else { 0 };

            for x in 0..fb.width {
                let top = fb.pixels[top_row + x];
                let bot = if has_bot_row {
                    fb.pixels[bot_row + x]
                } else {
                    Pixel::default()
                };
                emit_solid_cell(&mut fb.output_buf, top, bot, &mut last_fg, &mut last_bg);
            }

            if last_fg.is_some() || last_bg.is_some() {
                fb.output_buf.push_str("\x1b[0m");
                last_fg = None;
                last_bg = None;
            }
            if y + 2 < fb.height {
                fb.output_buf.push_str("\r\n");
            }
            y += 2;
        }

        &fb.output_buf
    }

    /// Exports the solid-shaded framebuffer as a compact SVG merging horizontal RGB runs.
    fn format_svg(&self, fb: &Framebuffer, transparent_bg: bool, crop_to_bounds: bool) -> String {
        let (x0, x1, y0, y1) = fb.filled_bounds(crop_to_bounds);
        let cols = (x1 - x0).max(1);
        let rows = (y1 - y0).max(1);
        let pad = 6.0_f32;
        let svg_w = pad * 2.0 + (cols as f32);
        let svg_h = pad * 2.0 + (rows as f32);

        let mut svg = String::with_capacity(cols * rows * 48);
        let _ = write!(
            svg,
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {:.1} {:.1}\" shape-rendering=\"crispEdges\">\n",
            svg_w, svg_h
        );
        if !transparent_bg {
            svg.push_str("  <rect width=\"100%\" height=\"100%\" fill=\"#0E0F12\"/>\n");
        }

        // Merge horizontal runs of identical RGB values into single `<rect>` spans to keep SVG compact.
        for y in y0..y1 {
            let row = y * fb.width;
            let ry = pad + ((y - y0) as f32);
            let mut x = x0;
            while x < x1 {
                let px = fb.pixels[row + x];
                if !px.filled {
                    x += 1;
                    continue;
                }
                let mut run_end = x + 1;
                while run_end < x1 {
                    let next = fb.pixels[row + run_end];
                    if !next.filled || next.rgb != px.rgb {
                        break;
                    }
                    run_end += 1;
                }
                let rx = pad + ((x - x0) as f32);
                let rw = (run_end - x) as f32;
                let _ = write!(
                    svg,
                    "  <rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"1.0\" fill=\"#{:02X}{:02X}{:02X}\"/>\n",
                    rx, ry, rw, px.rgb.0, px.rgb.1, px.rgb.2
                );
                x = run_end;
            }
        }

        svg.push_str("</svg>\n");
        svg
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that interactive solid diffing skips unchanged frames and updates only dirty rows.
    #[test]
    fn interactive_solid_diff_skips_unchanged_rows_and_erases_cleared_pixels() {
        let mut fb = Framebuffer::new(8, 4);
        fb.pixels[2] = Pixel {
            ch: b'#',
            rgb: (200, 100, 50),
            luma: 0.5,
            weight: 42,
            filled: true,
        };

        let first = SolidPresenter.format_terminal(&mut fb, Some("status")).to_string();
        assert!(first.contains("\x1b[1;3H"));
        assert!(first.contains("status"));

        let second = SolidPresenter.format_terminal(&mut fb, Some("status")).to_string();
        assert_eq!(second, "\x1b[?2026h\x1b[?2026l");

        fb.pixels[2] = Pixel::default();
        let third = SolidPresenter.format_terminal(&mut fb, Some("status")).to_string();
        assert!(third.contains("\x1b[1;3H "));
        assert!(!third.contains("status"));
    }
}
