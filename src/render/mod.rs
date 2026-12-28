pub mod ascii;
pub mod solid;
pub mod weights;

use crate::math::Vec3;
use crate::mesh::{Material, MaterialProperties, Mesh};
use crate::model::AsciiModel;

const CAMERA_DISTANCE: f32 = 4.35;
const CAMERA_FOV_FACTOR: f32 = 1.56;
const ASCII_RAMP: &[u8] = b" .,-~:;=!*#$@";

// Pre-normalized three-point studio light vectors to avoid per-pixel square roots.
const KEY_DIR: Vec3 = Vec3::new(-0.419_162_5, 0.499_003, 0.758_484_5);
const FILL_DIR: Vec3 = Vec3::new(0.761_549_3, 0.201_586_6, 0.615_959);
const HALF_VEC: Vec3 = Vec3::new(-0.223_510_6, 0.266_084_1, 0.937_679_2);

/// Computes perceptual luminance in `[0, 1]` to select crisp light or dark foreground digits.
#[inline]
pub fn perceived_luminance(rgb: (u8, u8, u8)) -> f32 {
    (0.2126 * f32::from(rgb.0) + 0.7152 * f32::from(rgb.1) + 0.0722 * f32::from(rgb.2)) / 255.0
}

/// Quantizes an 8-bit RGB triplet to 32 levels per channel to shrink terminal ANSI output.
#[inline]
pub fn quantize_term_rgb(rgb: (u8, u8, u8)) -> (u8, u8, u8) {
    (rgb.0 & !7, rgb.1 & !7, rgb.2 & !7)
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

/// Stores a single rasterized cell supporting ASCII, neural-weight, and solid RGB presenters.
#[derive(Clone, Copy)]
pub struct Pixel {
    pub ch: u8,
    pub rgb: (u8, u8, u8),
    pub luma: f32,
    pub weight: u8,
    pub filled: bool,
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

/// Holds reusable color, diff, and ANSI string buffers shared across frames with zero per-frame allocations.
pub struct Framebuffer {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<Pixel>,
    pub prev_pixels: Vec<Pixel>,
    pub has_prev_frame: bool,
    pub output_buf: String,
}

impl Framebuffer {
    /// Allocates a new framebuffer sized for the requested grid dimensions.
    pub fn new(width: usize, height: usize) -> Self {
        let count = width * height;
        Self {
            width,
            height,
            pixels: vec![Pixel::default(); count],
            prev_pixels: vec![Pixel::default(); count],
            has_prev_frame: false,
            output_buf: String::with_capacity(count * 24),
        }
    }

    /// Resizes internal pixel and diff buffers and invalidates previous-frame history.
    pub fn resize(&mut self, width: usize, height: usize) {
        if self.width == width && self.height == height {
            return;
        }
        self.width = width;
        self.height = height;
        let count = width * height;
        self.pixels.resize(count, Pixel::default());
        self.prev_pixels.resize(count, Pixel::default());
        self.has_prev_frame = false;
        self.output_buf.reserve(count * 24);
    }

    /// Copies the current frame into the previous-frame buffer after emitting an interactive frame.
    pub fn commit_diff(&mut self) {
        self.prev_pixels.copy_from_slice(&self.pixels);
        self.has_prev_frame = true;
    }

    /// Computes the tight bounding box `(x0, x1, y0, y1)` of filled pixels, or full bounds if empty.
    pub fn filled_bounds(&self, crop: bool) -> (usize, usize, usize, usize) {
        if !crop {
            return (0, self.width, 0, self.height);
        }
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

        if has_any {
            (min_x, max_x + 1, min_y, max_y + 1)
        } else {
            (0, self.width, 0, self.height)
        }
    }
}

/// Polymorphic presentation strategy transforming a rasterized `Framebuffer` into terminal or SVG output.
pub trait FramePresenter {
    /// Returns the human-readable mode label shown in the interactive status bar.
    fn mode_label(&self) -> String;

    /// Returns the projection cell aspect ratio for terminal or image output.
    fn aspect_ratio(&self, is_image_export: bool) -> f32;

    /// Computes the framebuffer `(width, height)` for the given terminal dimensions.
    fn terminal_grid_dims(&self, term_w: usize, term_h: usize) -> (usize, usize);

    /// Returns the default snapshot `(width, height)` when `--size` is omitted.
    fn default_snapshot_size(&self, is_svg_export: bool) -> (usize, usize);

    /// Formats the framebuffer into an ANSI terminal string (diffed when `status_line` is `Some`).
    fn format_terminal<'a>(&self, fb: &'a mut Framebuffer, status_line: Option<&str>) -> &'a str;

    /// Exports the framebuffer as a standalone SVG document.
    fn format_svg(&self, fb: &Framebuffer, transparent_bg: bool, crop_to_bounds: bool) -> String;
}

/// Stores projected screen-space vertex attributes for a single rasterized frame.
#[derive(Clone, Copy)]
struct ProjectedVertex {
    sx: f32,
    sy: f32,
    inv_z: f32,
    normal: Vec3,
    obj_pos: Vec3,
    ao: f32,
    material: Material,
}

impl Default for ProjectedVertex {
    /// Returns a zero-initialized projected vertex with default fallback material.
    fn default() -> Self {
        Self {
            sx: 0.0,
            sy: 0.0,
            inv_z: 0.0,
            normal: Vec3::default(),
            obj_pos: Vec3::default(),
            ao: 1.0,
            material: Material::Whitewash,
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
fn shade_pixel(normal: Vec3, obj_pos: Vec3, ao: f32, mat: MaterialProperties) -> Pixel {
    let n = normal.normalize();

    let key_diff = n.dot(KEY_DIR).max(0.0);
    let fill_diff = n.dot(FILL_DIR).max(0.0) * 0.28;
    let rim_base = 1.0 - n.z.max(0.0);
    let rim = rim_base * rim_base * rim_base.sqrt() * 0.22;

    let ndh = n.dot(HALF_VEC).max(0.0);
    let (spec, spec_tint) = if ndh > 0.0 {
        let p6 = {
            let p2 = ndh * ndh;
            p2 * p2 * p2
        };
        let p18 = p6 * p6 * p6;
        let p24 = p18 * p6;
        (p18 * mat.specular, p24 * mat.specular * 110.0)
    } else {
        (0.0, 0.0)
    };

    let ambient = 0.14;
    let light = ((ambient + key_diff * 0.86 + fill_diff) * ao + rim + spec).clamp(0.0, 1.25);

    let ascii_luma = (light * mat.ascii_albedo).clamp(0.0, 0.999);
    let ramp_idx =
        ((ascii_luma * ((ASCII_RAMP.len() - 1) as f32)).round() as usize).min(ASCII_RAMP.len() - 1);
    let ch = ASCII_RAMP[ramp_idx.max(1)];

    let (br, bg, bb) = mat.rgb;
    let color_gain = light.clamp(0.10, 1.12);
    let r = (br * color_gain + spec_tint).min(255.0) as u8;
    let g = (bg * color_gain + spec_tint).min(255.0) as u8;
    let b = (bb * color_gain + spec_tint).min(255.0) as u8;

    let weight_luma = ((light * 0.82 + mat.ascii_albedo * 0.18 - 0.14) / 0.92).clamp(0.0, 1.0);

    Pixel {
        ch,
        rgb: (r, g, b),
        luma: weight_luma,
        weight: hash_weight_digits(obj_pos),
        filled: true,
    }
}

/// Reusable CPU perspective software rasterizer with a Z-buffer and incremental edge stepping.
pub struct Rasterizer {
    aspect_ratio: f32,
    z_buffer: Vec<f32>,
    projected: Vec<ProjectedVertex>,
    pub framebuffer: Framebuffer,
}

impl Rasterizer {
    /// Allocates a new rasterizer and framebuffer sized for the requested grid dimensions.
    pub fn new(width: usize, height: usize, vertex_count: usize, aspect_ratio: f32) -> Self {
        Self {
            aspect_ratio,
            z_buffer: vec![0.0; width * height],
            projected: vec![ProjectedVertex::default(); vertex_count],
            framebuffer: Framebuffer::new(width, height),
        }
    }

    /// Resizes the Z-buffer and framebuffer when terminal dimensions change.
    pub fn resize(&mut self, width: usize, height: usize) {
        if self.framebuffer.width == width && self.framebuffer.height == height {
            return;
        }
        self.z_buffer.resize(width * height, 0.0);
        self.framebuffer.resize(width, height);
    }

    /// Projects and rasterizes any `AsciiModel` mesh into the internal framebuffer.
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
        self.framebuffer.pixels.fill(Pixel::default());

        let (sin_y, cos_y) = angle_y.sin_cos();
        let (sin_x, cos_x) = tilt_x.sin_cos();

        let width = self.framebuffer.width;
        let height = self.framebuffer.height;
        let w = width as f32;
        let h = height as f32;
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
            dst.material = v.material;
        }

        let max_x = (width as i32) - 1;
        let max_y = (height as i32) - 1;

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

            let same_mat = v0.material == v1.material && v1.material == v2.material;
            let m0 = mesh.resolve_material(v0.material);
            let m1 = if same_mat {
                m0
            } else {
                mesh.resolve_material(v1.material)
            };
            let m2 = if same_mat {
                m0
            } else {
                mesh.resolve_material(v2.material)
            };

            let start_cx = (x0 as f32) + 0.5;
            let start_cy = (y0 as f32) + 0.5;
            let mut row_w0 = edge_function(v1.sx, v1.sy, v2.sx, v2.sy, start_cx, start_cy);
            let mut row_w1 = edge_function(v2.sx, v2.sy, v0.sx, v0.sy, start_cx, start_cy);
            let mut row_w2 = edge_function(v0.sx, v0.sy, v1.sx, v1.sy, start_cx, start_cy);

            let dw0_dx = v1.sy - v2.sy;
            let dw1_dx = v2.sy - v0.sy;
            let dw2_dx = v0.sy - v1.sy;
            let dw0_dy = v2.sx - v1.sx;
            let dw1_dy = v0.sx - v2.sx;
            let dw2_dy = v1.sx - v0.sx;

            for py in y0..=y1 {
                let row_offset = (py as usize) * width;
                let (mut w0, mut w1, mut w2) = (row_w0, row_w1, row_w2);

                for px in x0..=x1 {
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
                            let mat_props = if same_mat {
                                m0
                            } else {
                                MaterialProperties {
                                    rgb: (
                                        b0 * m0.rgb.0 + b1 * m1.rgb.0 + b2 * m2.rgb.0,
                                        b0 * m0.rgb.1 + b1 * m1.rgb.1 + b2 * m2.rgb.1,
                                        b0 * m0.rgb.2 + b1 * m1.rgb.2 + b2 * m2.rgb.2,
                                    ),
                                    ascii_albedo: b0 * m0.ascii_albedo
                                        + b1 * m1.ascii_albedo
                                        + b2 * m2.ascii_albedo,
                                    specular: b0 * m0.specular
                                        + b1 * m1.specular
                                        + b2 * m2.specular,
                                }
                            };
                            self.framebuffer.pixels[idx] =
                                shade_pixel(normal, obj_pos, ao, mat_props);
                        }
                    }
                    w0 += dw0_dx;
                    w1 += dw1_dx;
                    w2 += dw2_dx;
                }

                row_w0 += dw0_dy;
                row_w1 += dw1_dy;
                row_w2 += dw2_dy;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models;

    /// Verifies perceptual luminance bounds and 32-level RGB quantization.
    #[test]
    fn luminance_and_quantization_bounds() {
        assert!((perceived_luminance((0, 0, 0))).abs() < 1e-6);
        assert!((perceived_luminance((255, 255, 255)) - 1.0).abs() < 1e-6);
        assert_eq!(quantize_term_rgb((255, 13, 8)), (248, 8, 8));
    }

    /// Verifies framebuffer tight cropping returns the minimal bounding box around filled pixels.
    #[test]
    fn framebuffer_filled_bounds_crops_tightly() {
        let mut fb = Framebuffer::new(10, 8);
        assert_eq!(fb.filled_bounds(true), (0, 10, 0, 8));

        fb.pixels[2 * 10 + 3].filled = true;
        fb.pixels[5 * 10 + 7].filled = true;
        assert_eq!(fb.filled_bounds(true), (3, 8, 2, 6));
        assert_eq!(fb.filled_bounds(false), (0, 10, 0, 8));
    }

    /// Verifies end-to-end CPU rasterization renders visible pixels for a built-in catalog model.
    #[test]
    fn rasterizer_renders_visible_frame_for_catalog_model() {
        let model = models::find_model("cervantes").unwrap();
        let mesh = model.build_mesh();
        let mut rasterizer = Rasterizer::new(64, 32, mesh.vertices.len(), 2.0);

        rasterizer.render_frame(
            model.as_ref(),
            &mesh,
            0.4,
            model.default_tilt_x(),
            model.default_scale(),
            0.0,
            0.0,
        );

        let filled_count = rasterizer
            .framebuffer
            .pixels
            .iter()
            .filter(|px| px.filled)
            .count();
        assert!(
            filled_count > 100,
            "expected visible rendered pixels, got {filled_count}"
        );
    }
}
