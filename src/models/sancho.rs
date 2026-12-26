use std::f32::consts::PI;

use crate::math::{sd_capsule, sd_ellipsoid, sd_round_cone, smin, Vec3};
use crate::mesh::{extract_surface_net, Material, Mesh, Vertex};
use crate::model::AsciiModel;

const PART_STATIC: u8 = 0;

/// Procedural 3D sculpture of Sancho Panza with his wide-brimmed hat, rotund peasant tunic, wineskin, and staff.
pub struct SanchoPanzaModel;

impl AsciiModel for SanchoPanzaModel {
    /// Returns the primary CLI identifier for Sancho Panza.
    fn id(&self) -> &'static str {
        "sancho"
    }

    /// Returns accepted CLI aliases for Sancho Panza.
    fn aliases(&self) -> &'static [&'static str] {
        &["sanchopanza", "sancho_panza", "escudero"]
    }

    /// Returns the human-readable title shown in interactive terminal mode.
    fn display_name(&self) -> &'static str {
        "Sancho Panza (3D ASCII)"
    }

    /// Returns a balanced viewing pitch for the broad hat brim and sturdy torso.
    fn default_tilt_x(&self) -> f32 {
        0.12
    }

    /// Returns the default framing scale for Sancho Panza.
    fn default_scale(&self) -> f32 {
        1.14
    }

    /// Builds Sancho Panza's body Surface Net, wide Manchurian felt hat, wineskin, and wooden staff.
    fn build_mesh(&self) -> Mesh {
        let mut mesh = Mesh::with_capacity(28_000, 56_000);
        extract_surface_net(
            &mut mesh,
            (68, 86, 66),
            Vec3::new(-0.92, -1.16, -0.72),
            Vec3::new(0.92, 1.06, 0.72),
            PART_STATIC,
            sancho_body_sdf,
            classify_sancho_material,
        );
        append_sancho_hat_brim(&mut mesh, Vec3::new(0.0, 0.67, -0.01), 1.0, PART_STATIC);
        // Sturdy oak walking staff held in his right hand.
        mesh.push_frustum_segment(
            Vec3::new(0.62, -1.06, 0.14),
            Vec3::new(0.66, 0.74, 0.18),
            0.032,
            0.026,
            16,
            Material::Timber,
            0.90,
            PART_STATIC,
        );
        // Brass buckle accent centered on his wide leather belt.
        mesh.push_box_z_rotated(
            Vec3::new(0.0, -0.34, 0.55),
            Vec3::new(0.08, 0.065, 0.035),
            Vec3::new(0.0, -0.34, 0.55),
            0.0,
            Material::GoldBrass,
            0.98,
            PART_STATIC,
        );
        mesh
    }
}

/// Evaluates the signed distance for Sancho Panza's round jovial head, generous belly, leather vest, and wineskin.
pub fn sancho_body_sdf(p: Vec3) -> f32 {
    let sym = Vec3::new(p.x.abs(), p.y, p.z);

    let bound = sd_ellipsoid(p, Vec3::new(0.0, -0.04, 0.0), Vec3::new(0.88, 1.12, 0.68));
    if bound > 0.14 {
        return bound;
    }

    // Round jovial head, full cheeks, broad nose, and rustic beard.
    let head_core = sd_ellipsoid(p, Vec3::new(0.0, 0.48, 0.02), Vec3::new(0.28, 0.29, 0.28));
    let cheeks = sd_ellipsoid(sym, Vec3::new(0.14, 0.42, 0.21), Vec3::new(0.12, 0.10, 0.11));
    let nose = sd_ellipsoid(p, Vec3::new(0.0, 0.46, 0.30), Vec3::new(0.068, 0.056, 0.072));
    let beard = sd_ellipsoid(p, Vec3::new(0.0, 0.30, 0.16), Vec3::new(0.24, 0.16, 0.21));
    let hat_crown = sd_ellipsoid(p, Vec3::new(0.0, 0.74, -0.01), Vec3::new(0.27, 0.21, 0.27));

    let mut fig = smin(head_core, cheeks, 0.06);
    fig = smin(fig, nose, 0.03);
    fig = smin(fig, beard, 0.05);
    fig = smin(fig, hat_crown, 0.03);

    // Broad sturdy shoulders and iconic generous peasant belly (panza).
    let shoulders = sd_ellipsoid(p, Vec3::new(0.0, 0.08, -0.02), Vec3::new(0.49, 0.24, 0.33));
    let belly = sd_ellipsoid(p, Vec3::new(0.0, -0.26, 0.10), Vec3::new(0.50, 0.44, 0.46));
    let belt_ring = sd_ellipsoid(p, Vec3::new(0.0, -0.34, 0.09), Vec3::new(0.525, 0.075, 0.475));
    fig = smin(fig, shoulders, 0.09);
    fig = smin(fig, belly, 0.10);
    fig = smin(fig, belt_ring, 0.03);

    // Leather wineskin (bota de vino) slung over his left hip.
    let wineskin = sd_round_cone(
        p,
        Vec3::new(-0.46, -0.26, 0.14),
        Vec3::new(-0.56, -0.52, 0.16),
        0.07,
        0.145,
    );
    fig = smin(fig, wineskin, 0.03);

    // Stocky arms: right arm gripping staff, left arm resting comfortably on his hip.
    let right_arm = sd_capsule(
        p,
        Vec3::new(0.46, 0.08, 0.0),
        Vec3::new(0.61, -0.14, 0.15),
        0.11,
    );
    let left_upper = sd_capsule(
        p,
        Vec3::new(-0.46, 0.08, 0.0),
        Vec3::new(-0.60, -0.16, 0.04),
        0.11,
    );
    let left_fore = sd_capsule(
        p,
        Vec3::new(-0.60, -0.16, 0.04),
        Vec3::new(-0.48, -0.32, 0.18),
        0.095,
    );
    fig = smin(fig, right_arm, 0.05);
    fig = smin(fig, left_upper, 0.05);
    fig = smin(fig, left_fore, 0.04);

    // Sturdy short legs planted firmly on a stone plinth.
    let leg = sd_capsule(
        sym,
        Vec3::new(0.20, -0.58, 0.0),
        Vec3::new(0.22, -0.98, 0.02),
        0.135,
    );
    let plinth = sd_ellipsoid(p, Vec3::new(0.0, -1.05, 0.0), Vec3::new(0.54, 0.09, 0.44));
    fig = smin(fig, leg, 0.06);
    fig = smin(fig, plinth, 0.04);

    fig
}

/// Assigns felt hat, skin, rustic beard, coarse linen shirt, leather vest, belt, and wineskin materials.
pub fn classify_sancho_material(p: Vec3) -> Material {
    if p.y < -0.97 {
        return Material::StoneBase;
    }
    if p.y > 0.63 {
        return Material::RoofTile;
    }
    if p.y > 0.20 && p.y < 0.64 && p.x.abs() < 0.30 {
        let eye_dx = p.x.abs() - 0.105;
        let eye_dy = p.y - 0.51;
        if p.z > 0.22 && (eye_dx * eye_dx + eye_dy * eye_dy) < 0.042 * 0.042 {
            return Material::EyeDark;
        }
        if p.y < 0.39 && p.z > 0.04 {
            return Material::Beard;
        }
        if p.z < -0.05 {
            return Material::Hair;
        }
        return Material::Skin;
    }
    // Leather wineskin hanging on his left hip.
    if p.x < -0.44 && p.y < -0.22 && p.y > -0.66 && p.z > 0.0 {
        return Material::CrimsonSeal;
    }
    // Wide leather belt around the belly.
    if p.y < -0.27 && p.y > -0.41 {
        return Material::Timber;
    }
    // Open peasant waistcoat over coarse off-white linen shirt sleeves and front.
    if p.y > -0.55 && p.x.abs() > 0.16 && p.x.abs() < 0.46 {
        return Material::RoofTile;
    }
    if p.y > -0.55 {
        return Material::Whitewash;
    }
    Material::Doublet
}

/// Appends Sancho's wide floppy Manchurian felt hat brim with gentle organic wave.
pub fn append_sancho_hat_brim(mesh: &mut Mesh, center: Vec3, scale: f32, part: u8) {
    const SEGS: usize = 44;
    let r_in = 0.24 * scale;
    let r_out = 0.54 * scale;
    let half_t = 0.022 * scale;

    for layer in [-half_t, half_t] {
        let base = mesh.vertices.len();
        let ny = if layer > 0.0 { 1.0 } else { -1.0 };
        for i in 0..SEGS {
            let theta = 2.0 * PI * (i as f32) / (SEGS as f32);
            let (st, ct) = theta.sin_cos();
            let droop = -0.045 * scale * (2.0 * theta).cos();
            mesh.vertices.push(Vertex {
                pos: Vec3::new(center.x + r_in * st, center.y + layer, center.z + r_in * ct),
                normal: Vec3::new(0.0, ny, 0.0),
                ao: 0.85,
                material: Material::RoofTile,
                part,
            });
            mesh.vertices.push(Vertex {
                pos: Vec3::new(center.x + r_out * st, center.y + layer + droop, center.z + r_out * ct),
                normal: Vec3::new(0.0, ny, 0.0),
                ao: 0.94,
                material: Material::RoofTile,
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
