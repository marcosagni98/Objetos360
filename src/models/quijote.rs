use std::f32::consts::PI;

use crate::math::{sd_capsule, sd_ellipsoid, sd_round_cone, smin, ssub, Vec3};
use crate::mesh::{extract_surface_net, Material, Mesh, Vertex};
use crate::model::AsciiModel;

const PART_STATIC: u8 = 0;
const PART_PENNANT: u8 = 1;

/// Procedural 3D sculpture of Don Quixote de La Mancha with Mambrino's brass basin helmet, lance, and shield.
pub struct DonQuijoteModel;

impl AsciiModel for DonQuijoteModel {
    /// Returns the primary CLI identifier for Don Quixote.
    fn id(&self) -> &'static str {
        "quijote"
    }

    /// Returns accepted CLI aliases for Don Quixote.
    fn aliases(&self) -> &'static [&'static str] {
        &["donquijote", "don_quijote", "caballero"]
    }

    /// Returns the human-readable title shown in interactive terminal mode.
    fn display_name(&self) -> &'static str {
        "Don Quijote de La Mancha (3D ASCII)"
    }

    /// Returns a slight tilt showcasing the brass basin helmet, cuirass, and tall lance.
    fn default_tilt_x(&self) -> f32 {
        0.10
    }

    /// Returns a projection scale framed for the tall lance and full knight silhouette.
    fn default_scale(&self) -> f32 {
        1.04
    }

    /// Builds the complete Don Quixote statue with armor, brass Mambrino helmet, lance, pennant, and shield.
    fn build_mesh(&self) -> Mesh {
        let mut mesh = Mesh::with_capacity(28_000, 56_000);
        extract_surface_net(
            &mut mesh,
            (64, 92, 60),
            Vec3::new(-0.88, -1.24, -0.58),
            Vec3::new(0.88, 1.24, 0.58),
            PART_STATIC,
            quijote_body_sdf,
            classify_quijote_material,
        );
        append_mambrino_brim(&mut mesh, Vec3::new(0.0, 0.72, 0.02), 1.0, PART_STATIC);
        append_lance_and_pennant(
            &mut mesh,
            Vec3::new(0.56, -1.08, 0.16),
            Vec3::new(0.62, 1.22, 0.24),
            1.0,
            PART_STATIC,
            PART_PENNANT,
        );
        append_round_shield(&mut mesh, Vec3::new(-0.56, -0.02, 0.14), 0.34, PART_STATIC);
        mesh
    }

    /// Applies a subtle wind-flutter wave along the crimson lance pennant (`PART_PENNANT`).
    #[inline]
    fn animate_part(
        &self,
        part: u8,
        pos: Vec3,
        normal: Vec3,
        elapsed_secs: f32,
        part_speed: f32,
    ) -> (Vec3, Vec3) {
        if part != PART_PENNANT || (elapsed_secs * part_speed).abs() < 1e-6 {
            return (pos, normal);
        }
        let dist_from_shaft = (pos.x - 0.62).abs();
        let wave = (elapsed_secs * part_speed * 3.2 - dist_from_shaft * 9.0).sin()
            * 0.045
            * (dist_from_shaft * 2.4).clamp(0.0, 1.0);
        (Vec3::new(pos.x, pos.y, pos.z + wave), normal)
    }
}

/// Evaluates the signed distance for Don Quixote's gaunt face, long beard, armored torso, and limbs.
pub fn quijote_body_sdf(p: Vec3) -> f32 {
    let sym = Vec3::new(p.x.abs(), p.y, p.z);

    let bound = sd_ellipsoid(p, Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.82, 1.22, 0.54));
    if bound > 0.14 {
        return bound;
    }

    // Long gaunt head and pronounced cheekbones (el Caballero de la Triste Figura).
    let skull = sd_ellipsoid(p, Vec3::new(0.0, 0.54, 0.0), Vec3::new(0.21, 0.31, 0.24));
    let cheek_hollow = sd_ellipsoid(sym, Vec3::new(0.16, 0.42, 0.14), Vec3::new(0.08, 0.09, 0.08));
    let mut fig = ssub(skull, cheek_hollow, 0.035);

    // Deep-set brow and prominent aquiline nose.
    let brow = sd_capsule(
        sym,
        Vec3::new(0.03, 0.57, 0.21),
        Vec3::new(0.15, 0.56, 0.17),
        0.036,
    );
    let eye_socket = sd_ellipsoid(sym, Vec3::new(0.09, 0.51, 0.21), Vec3::new(0.06, 0.048, 0.06));
    let nose = sd_round_cone(
        p,
        Vec3::new(0.0, 0.54, 0.22),
        Vec3::new(0.0, 0.41, 0.32),
        0.028,
        0.024,
    );
    fig = smin(fig, brow, 0.03);
    fig = ssub(fig, eye_socket, 0.025);
    fig = smin(fig, nose, 0.024);

    // Sweeping theatrical mustache and long pointed beard.
    let mustache = sd_round_cone(
        sym,
        Vec3::new(0.01, 0.37, 0.24),
        Vec3::new(0.23, 0.35, 0.19),
        0.040,
        0.014,
    );
    let beard = sd_round_cone(
        p,
        Vec3::new(0.0, 0.31, 0.20),
        Vec3::new(0.0, 0.07, 0.24),
        0.095,
        0.018,
    );
    fig = smin(fig, mustache, 0.018);
    fig = smin(fig, beard, 0.022);

    // Mambrino's brass basin dome sitting tilted atop the cranium.
    let basin_dome = sd_ellipsoid(p, Vec3::new(0.0, 0.78, 0.01), Vec3::new(0.25, 0.21, 0.26));
    fig = smin(fig, basin_dome, 0.02);

    // Thin neck and angular Renaissance breastplate (coraza) with pauldrons.
    let neck = sd_round_cone(
        p,
        Vec3::new(0.0, 0.28, -0.02),
        Vec3::new(0.0, 0.08, -0.02),
        0.095,
        0.115,
    );
    let cuirass = sd_ellipsoid(p, Vec3::new(0.0, -0.18, 0.0), Vec3::new(0.29, 0.41, 0.22));
    let waist = sd_ellipsoid(p, Vec3::new(0.0, -0.58, 0.0), Vec3::new(0.22, 0.22, 0.18));
    let pauldron = sd_ellipsoid(sym, Vec3::new(0.35, 0.03, 0.0), Vec3::new(0.14, 0.13, 0.15));
    fig = smin(fig, neck, 0.04);
    fig = smin(fig, cuirass, 0.05);
    fig = smin(fig, waist, 0.06);
    fig = smin(fig, pauldron, 0.04);

    // Right arm reaching forward to grip the tall lance.
    let right_upper = sd_capsule(
        p,
        Vec3::new(0.35, 0.0, 0.0),
        Vec3::new(0.46, -0.22, 0.08),
        0.072,
    );
    let right_fore = sd_capsule(
        p,
        Vec3::new(0.46, -0.22, 0.08),
        Vec3::new(0.56, -0.06, 0.19),
        0.062,
    );
    // Left arm braced behind the round iron adarga shield.
    let left_upper = sd_capsule(
        p,
        Vec3::new(-0.35, 0.0, 0.0),
        Vec3::new(-0.47, -0.16, 0.07),
        0.072,
    );
    let left_fore = sd_capsule(
        p,
        Vec3::new(-0.47, -0.16, 0.07),
        Vec3::new(-0.50, -0.04, 0.14),
        0.062,
    );
    fig = smin(fig, right_upper, 0.03);
    fig = smin(fig, right_fore, 0.025);
    fig = smin(fig, left_upper, 0.03);
    fig = smin(fig, left_fore, 0.025);

    // Lean armored tassets and thighs tapering cleanly onto a sculpted stone plinth.
    let thigh = sd_capsule(
        sym,
        Vec3::new(0.13, -0.66, 0.0),
        Vec3::new(0.15, -1.06, 0.02),
        0.088,
    );
    let plinth = sd_ellipsoid(p, Vec3::new(0.0, -1.14, 0.0), Vec3::new(0.44, 0.09, 0.34));
    fig = smin(fig, thigh, 0.04);
    fig = smin(fig, plinth, 0.03);

    fig
}

/// Assigns armor steel, brass helmet, crimson sash, skin, and beard materials to Don Quixote.
pub fn classify_quijote_material(p: Vec3) -> Material {
    if p.y < -1.06 {
        return Material::StoneBase;
    }
    if p.y > 0.65 {
        return Material::GoldBrass;
    }
    if p.y > 0.12 && p.y < 0.66 && p.x.abs() < 0.27 {
        let eye_dx = p.x.abs() - 0.09;
        let eye_dy = p.y - 0.51;
        if p.z > 0.16 && (eye_dx * eye_dx + eye_dy * eye_dy) < 0.038 * 0.038 {
            return Material::EyeDark;
        }
        if p.y < 0.39 && p.z > 0.12 {
            return Material::Beard;
        }
        if p.z < -0.04 {
            return Material::Hair;
        }
        return Material::Skin;
    }
    // Diagonal crimson knight's sash across the steel cuirass.
    let sash_line = (p.y + 0.18) - 0.9 * p.x;
    if p.y < 0.06 && p.y > -0.52 && sash_line.abs() < 0.085 && p.z > 0.08 {
        return Material::CrimsonSeal;
    }
    if p.y < -0.48 && p.y > -0.62 && p.x.abs() < 0.26 {
        return Material::Timber;
    }
    Material::ArmorSteel
}

/// Appends the iconic notched brim of Mambrino's barber basin helmet at the specified head center.
pub fn append_mambrino_brim(mesh: &mut Mesh, center: Vec3, scale: f32, part: u8) {
    const SEGS: usize = 40;
    let r_in = 0.21 * scale;
    let r_out = 0.37 * scale;
    let half_t = 0.018 * scale;

    for layer in [-half_t, half_t] {
        let base = mesh.vertices.len();
        let ny = if layer > 0.0 { 1.0 } else { -1.0 };
        for i in 0..SEGS {
            let theta = 2.0 * PI * (i as f32) / (SEGS as f32);
            let (st, ct) = theta.sin_cos();
            // Characteristic semicircular barber-basin neck notch on the front-right rim.
            let notch = if ct > 0.72 && st.abs() < 0.42 { 0.74 } else { 1.0 };
            let ro = r_out * notch;
            let tilt_y = -0.05 * scale * ct;
            mesh.vertices.push(Vertex {
                pos: Vec3::new(center.x + r_in * st, center.y + layer + tilt_y, center.z + r_in * ct),
                normal: Vec3::new(0.0, ny, 0.0),
                ao: 0.95,
                material: Material::GoldBrass,
                part,
            });
            mesh.vertices.push(Vertex {
                pos: Vec3::new(center.x + ro * st, center.y + layer + tilt_y, center.z + ro * ct),
                normal: Vec3::new(0.0, ny, 0.0),
                ao: 0.98,
                material: Material::GoldBrass,
                part,
            });
        }
        for i in 0..SEGS {
            let next = (i + 1) % SEGS;
            let v0 = base + i * 2;
            let v1 = v0 + 1;
            let v2 = base + next * 2;
            let v3 = v2 + 1;
            mesh.push_oriented_triangle(v0, v1, v3);
            mesh.push_oriented_triangle(v0, v3, v2);
        }
    }
}

/// Appends Don Quixote's tall oak lance, steel spearhead, and fluttering crimson pennant.
pub fn append_lance_and_pennant(
    mesh: &mut Mesh,
    bottom: Vec3,
    top: Vec3,
    scale: f32,
    shaft_part: u8,
    pennant_part: u8,
) {
    let dir = top.sub(bottom).normalize();
    let spear_base = top.sub(dir.scale(0.24 * scale));

    mesh.push_frustum_segment(
        bottom,
        spear_base,
        0.024 * scale,
        0.018 * scale,
        14,
        Material::Timber,
        0.92,
        shaft_part,
    );
    mesh.push_frustum_segment(
        spear_base,
        top,
        0.042 * scale,
        0.004 * scale,
        14,
        Material::ArmorSteel,
        0.98,
        shaft_part,
    );

    // Segmented swallowtail crimson pennant flying from just below the spearhead.
    let flag_top = spear_base.sub(dir.scale(0.03 * scale));
    const SEGMENTS: usize = 6;
    let flag_len = 0.34 * scale;
    let flag_h = 0.14 * scale;
    let base = mesh.vertices.len();
    for s in 0..=SEGMENTS {
        let t = (s as f32) / (SEGMENTS as f32);
        let x = flag_top.x + t * flag_len;
        let z = flag_top.z + 0.025 * scale * (t * PI * 1.5).sin();
        let taper = 1.0 - 0.65 * t;
        let y_top = flag_top.y - 0.02 * scale * t;
        let y_bot = y_top - flag_h * taper;
        mesh.vertices.push(Vertex {
            pos: Vec3::new(x, y_top, z),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 0.96,
            material: Material::CrimsonSeal,
            part: pennant_part,
        });
        mesh.vertices.push(Vertex {
            pos: Vec3::new(x, y_bot, z),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 0.92,
            material: Material::CrimsonSeal,
            part: pennant_part,
        });
    }
    for s in 0..SEGMENTS {
        let v0 = base + s * 2;
        let v1 = v0 + 1;
        let v2 = v0 + 2;
        let v3 = v0 + 3;
        // Emit double-sided triangles so the pennant remains visible from all 360 degrees.
        mesh.indices.push([v0, v1, v3]);
        mesh.indices.push([v0, v3, v2]);
        mesh.indices.push([v0, v3, v1]);
        mesh.indices.push([v0, v2, v3]);
    }
}

/// Appends a convex circular battered adarga shield with central brass boss.
pub fn append_round_shield(mesh: &mut Mesh, center: Vec3, radius: f32, part: u8) {
    let normal = Vec3::new(-0.82, 0.04, 0.57).normalize();
    let back = center.sub(normal.scale(0.035));
    let front = center.add(normal.scale(0.022));
    let boss_tip = center.add(normal.scale(0.085));

    mesh.push_frustum_segment(back, front, radius, radius * 0.96, 32, Material::ArmorSteel, 0.92, part);
    mesh.push_frustum_segment(
        front,
        boss_tip,
        radius * 0.24,
        radius * 0.05,
        20,
        Material::GoldBrass,
        0.98,
        part,
    );
}
