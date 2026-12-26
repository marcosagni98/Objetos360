use crate::math::Vec3;
use crate::mesh::{Material, Mesh};
use crate::model::AsciiModel;

const CAMERA_DISTANCE: f32 = 4.35;
const CAMERA_FOV_FACTOR: f32 = 1.56;
const ASCII_CHAR_ASPECT: f32 = 2.05;
const WEIGHT_TERM_ASPECT: f32 = 1.02;
const WEIGHT_SVG_ASPECT: f32 = 1.0;
const ASCII_RAMP: &[u8] = b" .,-~:;=!*#$@";

/// Selects the visual rendering mode for the 3D rasterizer.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RenderStyle {
    /// Classic shaded ASCII glyphs (1 terminal column per cell).
    Ascii,
    /// Neural tensor weight tiles displaying 2-digit numbers (00..99) on colored squares.
    Weights,
}

/// Selects the color ramp applied in `RenderStyle::Weights`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WeightPalette {
    /// Thermal attention ramp on Obsidiana (#0E0F12): navy -> blue -> lavender -> rose -> coral -> cream.
    Thermal,
    /// Monochrome Research Blue ramp on Alabastro (#F5F4F0): deep navy -> cobalt -> ice blue.
    Cobalt,
}

impl WeightPalette {
    /// Resolves a CLI palette name into a `WeightPalette` variant.
    pub fn from_str(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "thermal" | "dark" | "calor" | "coral" | "obsidian" => Some(Self::Thermal),
            "cobalt" | "light" | "blue" | "azul" | "alabaster" => Some(Self::Cobalt),
            _ => None,
        }
    }

    /// Returns the default canvas background hex color for SVG export.
    pub fn canvas_hex(self) -> &'static str {
        match self {
            Self::Thermal => "#0E0F12",
            Self::Cobalt => "#F5F4F0",
        }
    }

    /// Maps normalized surface shading intensity `t` in `[0, 1]` to a tile RGB color.
    pub fn sample_rgb(self, t: f32) -> (u8, u8, u8) {
        let stops: &[(f32, (f32, f32, f32))] = match self {
            Self::Thermal => &[
                (0.00, (19.0, 24.0, 46.0)),
                (0.22, (36.0, 58.0, 150.0)),
                (0.42, (67.0, 97.0, 238.0)),
                (0.58, (158.0, 140.0, 230.0)),
                (0.72, (227.0, 129.0, 159.0)),
                (0.86, (232.0, 100.0, 75.0)),
                (1.00, (246.0, 220.0, 158.0)),
            ],
            Self::Cobalt => &[
                (0.00, (17.0, 28.0, 89.0)),
                (0.26, (43.0, 76.0, 230.0)),
                (0.54, (110.0, 135.0, 238.0)),
                (0.80, (181.0, 196.0, 247.0)),
                (1.00, (236.0, 239.0, 249.0)),
            ],
        };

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

/// Computes perceptual luminance in `[0, 1]` to select crisp light or dark tile digits.
#[inline]
fn perceived_luminance(rgb: (u8, u8, u8)) -> f32 {
    (0.2126 * (rgb.0 as f32) + 0.7152 * (rgb.1 as f32) + 0.0722 * (rgb.2 as f32)) / 255.0
}

/// Hashes a quantized 3D object-space position into a deterministic two-digit tensor weight (0..=99).
#[inline]
fn hash_weight_digits(obj_pos: Vec3) -> u8 {
    let qx = (obj_pos.x * 42.0).floor() as i32;
    let qy = (obj_pos.y * 42.0).floor() as i32;
    let qz = (obj_pos.z * 42.0).floor() as i32;
    let mut h = (qx.wrapping_mul(374_761_393))
        ^ (qy.wrapping_mul(668_265_263))
        ^ (qz.wrapping_mul(2_147_483_647));
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    h ^= h >> 16;
    ((h as u32) % 100) as u8
}

/// Stores projected screen-space vertex attributes for a single rasterized frame.
#[derive(Clone, Copy, Default)]
struct ProjectedVertex {
    sx: f32,
    sy: f32,
    inv_z: f32,
    normal: Vec3,
    obj_pos: Vec3,
    ao: f32,
    material_idx: u8,
}

/// Stores a single rasterized cell supporting both ASCII glyphs and weight-matrix tiles.
#[derive(Clone, Copy)]
struct Pixel {
    ch: u8,
    rgb: (u8, u8, u8),
    luma: f32,
    weight: u8,
    filled: bool,
}

impl Default for Pixel {
    /// Returns an empty background cell.
    fn default() -> Self {
        Self {
            ch: b' ',
            rgb: (0, 0, 0),
            luma: 0.0,
            weight: 0,
            filled: false,
        }
    }
}

/// Computes the signed 2D edge function used for barycentric triangle rasterization.
#[inline]
fn edge_function(ax: f32, ay: f32, bx: f32, by: f32, cx: f32, cy: f32) -> f32 {
    (bx - ax) * (cy - ay) - (by - ay) * (cx - ax)
}

/// Computes three-point studio lighting, ASCII glyph, TrueColor RGB, and weight-tile metadata.
#[inline]
fn shade_pixel(normal: Vec3, obj_pos: Vec3, ao: f32, material: Material) -> Pixel {
    let n = normal.normalize();

    let key_dir = Vec3::new(-0.42, 0.50, 0.76).normalize();
    let fill_dir = Vec3::new(0.68, 0.18, 0.55).normalize();
    let view_dir = Vec3::new(0.0, 0.0, 1.0);
    let half_vec = key_dir.add(view_dir).normalize();

    let key_diff = n.dot(key_dir).max(0.0);
    let fill_diff = n.dot(fill_dir).max(0.0) * 0.28;
    let rim = (1.0 - n.dot(view_dir).max(0.0)).powf(2.4) * 0.22;
    let spec = n.dot(half_vec).max(0.0).powf(18.0) * material.specular_strength();

    let ambient = 0.14;
    let light = ((ambient + key_diff * 0.86 + fill_diff) * ao + rim + spec).clamp(0.0, 1.25);

    let ascii_luma = (light * material.ascii_albedo()).clamp(0.0, 0.999);
    let ramp_idx = ((ascii_luma * ((ASCII_RAMP.len() - 1) as f32)).round() as usize)
        .min(ASCII_RAMP.len() - 1);
    let ch = ASCII_RAMP[ramp_idx.max(1)];

    let (br, bg, bb) = material.base_rgb();
    let color_gain = light.clamp(0.10, 1.12);
    let r = (br * color_gain).min(255.0) as u8;
    let g = (bg * color_gain).min(255.0) as u8;
    let b = (bb * color_gain).min(255.0) as u8;

    // Combine surface lighting with a subtle material luminance bias so weight heatmaps stay sculpted.
    let weight_luma = ((light * 0.82 + material.ascii_albedo() * 0.18 - 0.14) / 0.92).clamp(0.0, 1.0);

    Pixel {
        ch,
        rgb: (r, g, b),
        luma: weight_luma,
        weight: hash_weight_digits(obj_pos),
        filled: true,
    }
}

/// Reusable CPU perspective software rasterizer with a Z-buffer and zero per-frame allocations.
pub struct Renderer {
    width: usize,
    height: usize,
    aspect_ratio: f32,
    z_buffer: Vec<f32>,
    pixels: Vec<Pixel>,
    projected: Vec<ProjectedVertex>,
    output_buf: String,
}

impl Renderer {
    /// Allocates a new renderer sized for the requested grid dimensions and cell aspect ratio.
    pub fn new(width: usize, height: usize, vertex_count: usize, aspect_ratio: f32) -> Self {
        let count = width * height;
        Self {
            width,
            height,
            aspect_ratio,
            z_buffer: vec![0.0; count],
            pixels: vec![Pixel::default(); count],
            projected: vec![ProjectedVertex::default(); vertex_count],
            output_buf: String::with_capacity(count * 24),
        }
    }

    /// Returns the recommended projection aspect ratio for a given style and export target.
    pub fn aspect_for(style: RenderStyle, is_svg: bool) -> f32 {
        match (style, is_svg) {
            (RenderStyle::Ascii, _) => ASCII_CHAR_ASPECT,
            (RenderStyle::Weights, true) => WEIGHT_SVG_ASPECT,
            (RenderStyle::Weights, false) => WEIGHT_TERM_ASPECT,
        }
    }

    /// Resizes internal color and depth buffers when the terminal dimensions change.
    pub fn resize(&mut self, width: usize, height: usize) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        let count = width * height;
        self.z_buffer.resize(count, 0.0);
        self.pixels.resize(count, Pixel::default());
        self.output_buf.reserve(count * 24);
    }

    /// Projects and rasterizes any `AsciiModel` mesh for the given rotation, tilt, scale, and animation time.
    #[allow(clippy::too_many_arguments)]
    pub fn render_frame(
        &mut self,
        model: &dyn AsciiModel,
        mesh: &Mesh,
        angle_y: f32,
        tilt_x: f32,
        scale: f32,
        elapsed_secs: f32,
        part_speed: f32,
    ) {
        self.z_buffer.fill(0.0);
        self.pixels.fill(Pixel::default());

        let (sin_y, cos_y) = angle_y.sin_cos();
        let (sin_x, cos_x) = tilt_x.sin_cos();

        let w = self.width as f32;
        let h = self.height as f32;
        let effective_h = h.min(w / self.aspect_ratio);
        let proj_scale = effective_h * CAMERA_FOV_FACTOR * scale;
        let half_w = w * 0.5;
        let half_h = h * 0.50;

        for (dst, v) in self.projected.iter_mut().zip(mesh.vertices.iter()) {
            let (anim_pos, anim_norm) =
                model.animate_part(v.part, v.pos, v.normal, elapsed_secs, part_speed);
            let p_rot = anim_pos.rotate_y(sin_y, cos_y).rotate_x(sin_x, cos_x);
            let n_rot = anim_norm.rotate_y(sin_y, cos_y).rotate_x(sin_x, cos_x);
            let depth = (CAMERA_DISTANCE - p_rot.z).max(0.2);
            let inv_z = 1.0 / depth;

            dst.sx = half_w + p_rot.x * inv_z * proj_scale * self.aspect_ratio;
            dst.sy = half_h - p_rot.y * inv_z * proj_scale;
            dst.inv_z = inv_z;
            dst.normal = n_rot;
            dst.obj_pos = anim_pos;
            dst.ao = v.ao;
            dst.material_idx = v.material as u8;
        }

        let max_x = (self.width as i32) - 1;
        let max_y = (self.height as i32) - 1;

        for &[i0, i1, i2] in &mesh.indices {
            let v0 = self.projected[i0];
            let v1 = self.projected[i1];
            let v2 = self.projected[i2];

            // Screen Y points downward, so outward CCW world triangles have negative 2D signed area.
            let area = edge_function(v0.sx, v0.sy, v1.sx, v1.sy, v2.sx, v2.sy);
            if area >= -1e-4 {
                continue;
            }
            let inv_area = 1.0 / area;

            let min_x = v0.sx.min(v1.sx).min(v2.sx).floor() as i32;
            let max_tx = v0.sx.max(v1.sx).max(v2.sx).ceil() as i32;
            let min_y = v0.sy.min(v1.sy).min(v2.sy).floor() as i32;
            let max_ty = v0.sy.max(v1.sy).max(v2.sy).ceil() as i32;

            if max_tx < 0 || max_ty < 0 || min_x > max_x || min_y > max_y {
                continue;
            }

            let x0 = min_x.max(0);
            let x1 = max_tx.min(max_x);
            let y0 = min_y.max(0);
            let y1 = max_ty.min(max_y);

            for py in y0..=y1 {
                let cy = (py as f32) + 0.5;
                let row_offset = (py as usize) * self.width;
                for px in x0..=x1 {
                    let cx = (px as f32) + 0.5;

                    let w0 = edge_function(v1.sx, v1.sy, v2.sx, v2.sy, cx, cy);
                    let w1 = edge_function(v2.sx, v2.sy, v0.sx, v0.sy, cx, cy);
                    let w2 = edge_function(v0.sx, v0.sy, v1.sx, v1.sy, cx, cy);

                    if w0 <= 0.0 && w1 <= 0.0 && w2 <= 0.0 {
                        let b0 = w0 * inv_area;
                        let b1 = w1 * inv_area;
                        let b2 = w2 * inv_area;

                        let inv_z = b0 * v0.inv_z + b1 * v1.inv_z + b2 * v2.inv_z;
                        let idx = row_offset + (px as usize);

                        if inv_z > self.z_buffer[idx] {
                            self.z_buffer[idx] = inv_z;
                            let normal = Vec3::new(
                                b0 * v0.normal.x + b1 * v1.normal.x + b2 * v2.normal.x,
                                b0 * v0.normal.y + b1 * v1.normal.y + b2 * v2.normal.y,
                                b0 * v0.normal.z + b1 * v1.normal.z + b2 * v2.normal.z,
                            );
                            let obj_pos = Vec3::new(
                                b0 * v0.obj_pos.x + b1 * v1.obj_pos.x + b2 * v2.obj_pos.x,
                                b0 * v0.obj_pos.y + b1 * v1.obj_pos.y + b2 * v2.obj_pos.y,
                                b0 * v0.obj_pos.z + b1 * v1.obj_pos.z + b2 * v2.obj_pos.z,
                            );
                            let ao = b0 * v0.ao + b1 * v1.ao + b2 * v2.ao;
                            let dom_mat = if b0 >= b1 && b0 >= b2 {
                                v0.material_idx
                            } else if b1 >= b2 {
                                v1.material_idx
                            } else {
                                v2.material_idx
                            };
                            self.pixels[idx] =
                                shade_pixel(normal, obj_pos, ao, Material::from_u8(dom_mat));
                        }
                    }
                }
            }
        }
    }

    /// Serializes the rasterized framebuffer into classic ASCII/ANSI text.
    pub fn format_ascii_frame(&mut self, use_color: bool, status_line: Option<&str>) -> &str {
        use std::fmt::Write as _;

        self.output_buf.clear();
        if status_line.is_some() {
            self.output_buf.push_str("\x1b[H");
        }

        let mut last_rgb: Option<(u8, u8, u8)> = None;

        for y in 0..self.height {
            let row_start = y * self.width;
            for x in 0..self.width {
                let px = self.pixels[row_start + x];
                if !px.filled {
                    self.output_buf.push(' ');
                    continue;
                }
                if use_color {
                    let qrgb = (px.rgb.0 & !3, px.rgb.1 & !3, px.rgb.2 & !3);
                    if last_rgb != Some(qrgb) {
                        let _ = write!(
                            self.output_buf,
                            "\x1b[38;2;{};{};{}m",
                            qrgb.0, qrgb.1, qrgb.2
                        );
                        last_rgb = Some(qrgb);
                    }
                }
                self.output_buf.push(px.ch as char);
            }

            if use_color && last_rgb.is_some() {
                self.output_buf.push_str("\x1b[0m");
                last_rgb = None;
            }
            if y + 1 < self.height || status_line.is_some() {
                self.output_buf.push_str("\r\n");
            }
        }

        if let Some(status) = status_line {
            let truncated: String = status.chars().take(self.width).collect();
            let _ = write!(
                self.output_buf,
                "\x1b[38;2;150;150;160m{:<width$}\x1b[0m",
                truncated,
                width = self.width
            );
        }

        &self.output_buf
    }

    /// Serializes the rasterized framebuffer as a 2-column-per-tile ANSI neural-weight matrix.
    pub fn format_weights_frame(
        &mut self,
        palette: WeightPalette,
        use_color: bool,
        status_line: Option<&str>,
    ) -> &str {
        use std::fmt::Write as _;

        self.output_buf.clear();
        if status_line.is_some() {
            self.output_buf.push_str("\x1b[H");
        }

        let mut style_active = false;
        let term_cols = self.width * 2;

        for y in 0..self.height {
            let row_start = y * self.width;
            for x in 0..self.width {
                let px = self.pixels[row_start + x];
                if !px.filled {
                    if style_active {
                        self.output_buf.push_str("\x1b[0m");
                        style_active = false;
                    }
                    self.output_buf.push_str("  ");
                    continue;
                }

                if use_color {
                    let bg = palette.sample_rgb(px.luma);
                    let fg = if perceived_luminance(bg) > 0.36 {
                        (14, 15, 18)
                    } else {
                        (245, 244, 240)
                    };
                    let _ = write!(
                        self.output_buf,
                        "\x1b[48;2;{};{};{};38;2;{};{};{}m{:02}",
                        bg.0, bg.1, bg.2, fg.0, fg.1, fg.2, px.weight
                    );
                    style_active = true;
                } else {
                    let _ = write!(self.output_buf, "{:02}", px.weight);
                }
            }

            if style_active {
                self.output_buf.push_str("\x1b[0m");
                style_active = false;
            }
            if y + 1 < self.height || status_line.is_some() {
                self.output_buf.push_str("\r\n");
            }
        }

        if let Some(status) = status_line {
            let truncated: String = status.chars().take(term_cols).collect();
            let _ = write!(
                self.output_buf,
                "\x1b[38;2;150;150;160m{:<width$}\x1b[0m",
                truncated,
                width = term_cols
            );
        }

        &self.output_buf
    }

    /// Exports the current weight-matrix framebuffer as a self-contained crisp square-tile SVG.
    pub fn format_weights_svg(
        &self,
        palette: WeightPalette,
        transparent_bg: bool,
        crop_to_bounds: bool,
    ) -> String {
        use std::fmt::Write as _;

        let mut min_x = self.width;
        let mut max_x = 0usize;
        let mut min_y = self.height;
        let mut max_y = 0usize;
        let mut has_any = false;

        for y in 0..self.height {
            let row = y * self.width;
            for x in 0..self.width {
                if self.pixels[row + x].filled {
                    has_any = true;
                    min_x = min_x.min(x);
                    max_x = max_x.max(x);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y);
                }
            }
        }

        let (x0, x1, y0, y1) = if crop_to_bounds && has_any {
            (min_x, max_x + 1, min_y, max_y + 1)
        } else {
            (0, self.width, 0, self.height)
        };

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
                palette.canvas_hex()
            );
        }
        svg.push_str("  <g font-family=\"'JetBrains Mono', Consolas, monospace\" font-size=\"8.6\" font-weight=\"600\" text-anchor=\"middle\" dominant-baseline=\"central\">\n");

        for y in y0..y1 {
            let row = y * self.width;
            let ry = pad + ((y - y0) as f32) * step;
            let ty = ry + cell * 0.52;
            for x in x0..x1 {
                let px = self.pixels[row + x];
                if !px.filled {
                    continue;
                }
                let rx = pad + ((x - x0) as f32) * step;
                let tx = rx + cell * 0.5;
                let bg = palette.sample_rgb(px.luma);
                let fg = if perceived_luminance(bg) > 0.38 {
                    "#0E0F12"
                } else {
                    "#F5F4F0"
                };
                let stroke = if palette == WeightPalette::Cobalt && perceived_luminance(bg) > 0.80 {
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
