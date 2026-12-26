use std::f32::consts::PI;

use crate::math::{sd_capsule, sd_ellipsoid, sd_round_cone, smin, ssub, Vec3};
use crate::mesh::{extract_surface_net, Material, Mesh, Vertex};
use crate::model::AsciiModel;

/// Procedural 3D sculpture of Miguel de Cervantes wearing a 16-pleat Spanish Golden Age ruff (gorguera).
pub struct CervantesModel;

impl AsciiModel for CervantesModel {
    /// Returns the CLI identifier for the Cervantes bust.
    fn id(&self) -> &'static str {
        "cervantes"
    }

    /// Returns accepted CLI aliases for the Cervantes bust.
    fn aliases(&self) -> &'static [&'static str] {
        &["busto", "bust"]
    }

    /// Returns the human-readable title shown in interactive terminal mode.
    fn display_name(&self) -> &'static str {
        "Miguel de Cervantes (3D ASCII)"
    }

    /// Builds the unified watertight body Surface Net and analytical pleated ruff mesh.
    fn build_mesh(&self) -> Mesh {
        let mut mesh = Mesh::with_capacity(48_000, 96_000);
        extract_surface_net(
            &mut mesh,
            (76, 96, 76),
            Vec3::new(-1.08, -1.32, -0.78),
            Vec3::new(1.08, 1.24, 0.78),
            0,
            cervantes_body_sdf,
            classify_body_material,
        );
        build_pleated_ruff_mesh(&mut mesh);
        mesh
    }
}

/// Evaluates the signed distance to the sculpted head, face, hair, beard, neck, and doublet.
fn cervantes_body_sdf(p: Vec3) -> f32 {
    let sym = Vec3::new(p.x.abs(), p.y, p.z);

    let bound = sd_ellipsoid(p, Vec3::new(0.0, -0.02, -0.02), Vec3::new(1.06, 1.30, 0.72));
    if bound > 0.14 {
        return bound;
    }

    let cranium = sd_ellipsoid(p, Vec3::new(0.0, 0.56, -0.06), Vec3::new(0.46, 0.54, 0.52));
    let forehead_dome = sd_ellipsoid(p, Vec3::new(0.0, 0.72, 0.06), Vec3::new(0.43, 0.33, 0.43));
    let jaw = sd_ellipsoid(p, Vec3::new(0.0, 0.21, 0.05), Vec3::new(0.35, 0.36, 0.39));
    let chin = sd_ellipsoid(p, Vec3::new(0.0, -0.02, 0.22), Vec3::new(0.18, 0.16, 0.21));

    let mut head = smin(cranium, forehead_dome, 0.14);
    head = smin(head, jaw, 0.14);
    head = smin(head, chin, 0.10);

    let cheekbone = sd_ellipsoid(
        sym,
        Vec3::new(0.25, 0.32, 0.32),
        Vec3::new(0.145, 0.11, 0.145),
    );
    let cheek_hollow = sd_ellipsoid(
        sym,
        Vec3::new(0.29, 0.14, 0.26),
        Vec3::new(0.125, 0.115, 0.125),
    );
    head = smin(head, cheekbone, 0.075);
    head = ssub(head, cheek_hollow, 0.065);

    let brow = sd_capsule(
        sym,
        Vec3::new(0.04, 0.525, 0.42),
        Vec3::new(0.32, 0.495, 0.33),
        0.068,
    );
    let eye_socket = sd_ellipsoid(
        sym,
        Vec3::new(0.185, 0.405, 0.42),
        Vec3::new(0.13, 0.095, 0.13),
    );
    head = smin(head, brow, 0.065);
    head = ssub(head, eye_socket, 0.05);

    let eyeball = sym.sub(Vec3::new(0.185, 0.405, 0.37)).length() - 0.084;
    let upper_lid = sd_ellipsoid(
        sym,
        Vec3::new(0.185, 0.448, 0.405),
        Vec3::new(0.105, 0.042, 0.075),
    );
    let lower_lid = sd_ellipsoid(
        sym,
        Vec3::new(0.185, 0.352, 0.40),
        Vec3::new(0.098, 0.032, 0.058),
    );
    head = head.min(eyeball);
    head = smin(head, upper_lid, 0.02);
    head = smin(head, lower_lid, 0.02);

    let nose_upper = sd_round_cone(
        p,
        Vec3::new(0.0, 0.455, 0.43),
        Vec3::new(0.0, 0.285, 0.595),
        0.050,
        0.060,
    );
    let nose_lower = sd_round_cone(
        p,
        Vec3::new(0.0, 0.285, 0.595),
        Vec3::new(0.0, 0.185, 0.625),
        0.056,
        0.046,
    );
    let nose_base = sd_capsule(
        p,
        Vec3::new(0.0, 0.195, 0.60),
        Vec3::new(0.0, 0.215, 0.44),
        0.046,
    );
    let nostril_wing = sd_ellipsoid(
        sym,
        Vec3::new(0.078, 0.205, 0.50),
        Vec3::new(0.054, 0.046, 0.058),
    );
    let mut nose = smin(nose_upper, nose_lower, 0.03);
    nose = smin(nose, nose_base, 0.028);
    nose = smin(nose, nostril_wing, 0.028);
    head = smin(head, nose, 0.04);

    let lower_lip = sd_capsule(
        sym,
        Vec3::new(0.0, 0.035, 0.455),
        Vec3::new(0.090, 0.040, 0.425),
        0.042,
    );
    let mouth_crease = sd_capsule(
        sym,
        Vec3::new(0.0, 0.072, 0.48),
        Vec3::new(0.115, 0.068, 0.445),
        0.025,
    );
    head = smin(head, lower_lip, 0.02);
    head = ssub(head, mouth_crease, 0.015);

    let ear_outer = sd_ellipsoid(
        sym,
        Vec3::new(0.475, 0.29, -0.02),
        Vec3::new(0.062, 0.15, 0.095),
    );
    let ear_bowl = sd_ellipsoid(
        sym,
        Vec3::new(0.515, 0.29, 0.015),
        Vec3::new(0.045, 0.092, 0.052),
    );
    let ear = ssub(ear_outer, ear_bowl, 0.02);
    head = smin(head, ear, 0.032);

    let mustache_inner = sd_round_cone(
        sym,
        Vec3::new(0.018, 0.122, 0.515),
        Vec3::new(0.165, 0.100, 0.48),
        0.080,
        0.068,
    );
    let mustache_wing = sd_round_cone(
        sym,
        Vec3::new(0.16, 0.100, 0.48),
        Vec3::new(0.355, 0.112, 0.365),
        0.064,
        0.026,
    );
    let mustache_texture = 0.010 * (p.x * 42.0).sin() * (p.y * 26.0).cos();
    let mustache = smin(mustache_inner, mustache_wing, 0.032) + mustache_texture;

    let goatee_upper = sd_round_cone(
        p,
        Vec3::new(0.0, -0.015, 0.415),
        Vec3::new(0.0, -0.15, 0.465),
        0.145,
        0.095,
    );
    let goatee_tip = sd_round_cone(
        p,
        Vec3::new(0.0, -0.14, 0.465),
        Vec3::new(0.0, -0.34, 0.505),
        0.096,
        0.022,
    );
    let jaw_beard = sd_round_cone(
        sym,
        Vec3::new(0.12, -0.05, 0.34),
        Vec3::new(0.35, 0.15, 0.15),
        0.066,
        0.044,
    );
    let beard_texture = 0.009 * (p.x * 38.0).cos();
    let goatee = smin(goatee_upper, goatee_tip, 0.035) + beard_texture;
    let facial_hair = smin(mustache, smin(goatee, jaw_beard, 0.045), 0.028);
    head = smin(head, facial_hair, 0.028);

    let hair_wave = 0.015 * (p.y * 20.0 + p.x * 11.0).sin();
    let side_hair = sd_ellipsoid(
        sym,
        Vec3::new(0.465, 0.47, -0.07),
        Vec3::new(0.13, 0.27, 0.28),
    ) + hair_wave;
    let back_hair = sd_ellipsoid(
        p,
        Vec3::new(0.0, 0.41, -0.31),
        Vec3::new(0.49, 0.45, 0.36),
    ) + hair_wave;
    let hair = smin(side_hair, back_hair, 0.09);
    head = smin(head, hair, 0.042);

    let neck = sd_round_cone(
        p,
        Vec3::new(0.0, 0.04, -0.05),
        Vec3::new(0.0, -0.46, -0.04),
        0.24,
        0.28,
    );
    let torso_core = sd_ellipsoid(
        p,
        Vec3::new(0.0, -0.84, -0.06),
        Vec3::new(0.98, 0.56, 0.47),
    );
    let bust_cut = -(p.y + 1.12 - 0.20 * (p.x * p.x));
    let doublet = ssub(torso_core, -bust_cut, 0.04);

    let mut body = smin(head, neck, 0.09);
    body = smin(body, doublet, 0.08);

    for i in 0..3 {
        let by = -0.78 - (i as f32) * 0.115;
        let bz = 0.39 - (i as f32) * 0.032;
        let btn = p.sub(Vec3::new(0.0, by, bz)).length() - 0.036;
        body = smin(body, btn, 0.012);
    }

    body
}

/// Assigns a semantic material to a surface point on the Cervantes body mesh.
fn classify_body_material(p: Vec3) -> Material {
    let ax = p.x.abs();

    if p.y < -0.44 {
        for i in 0..3 {
            let by = -0.78 - (i as f32) * 0.115;
            let bz = 0.39 - (i as f32) * 0.032;
            if p.sub(Vec3::new(0.0, by, bz)).length() < 0.048 {
                return Material::Button;
            }
        }
        return Material::Doublet;
    }

    let eye_dx = ax - 0.185;
    let eye_dy = p.y - 0.405;
    if p.z > 0.39 && (eye_dx * eye_dx + eye_dy * eye_dy) < 0.058 * 0.058 {
        return Material::EyeDark;
    }

    let brow_dist = sd_capsule(
        Vec3::new(ax, p.y, p.z),
        Vec3::new(0.06, 0.525, 0.44),
        Vec3::new(0.30, 0.495, 0.35),
        0.044,
    );
    if brow_dist < 0.016 && p.z > 0.28 {
        return Material::Hair;
    }

    let sym = Vec3::new(ax, p.y, p.z);
    let m1 = sd_round_cone(
        sym,
        Vec3::new(0.018, 0.122, 0.515),
        Vec3::new(0.165, 0.100, 0.48),
        0.085,
        0.072,
    );
    let m2 = sd_round_cone(
        sym,
        Vec3::new(0.16, 0.100, 0.48),
        Vec3::new(0.355, 0.112, 0.365),
        0.068,
        0.032,
    );
    let g1 = sd_round_cone(
        p,
        Vec3::new(0.0, -0.015, 0.415),
        Vec3::new(0.0, -0.15, 0.465),
        0.152,
        0.102,
    );
    let g2 = sd_round_cone(
        p,
        Vec3::new(0.0, -0.14, 0.465),
        Vec3::new(0.0, -0.34, 0.505),
        0.102,
        0.030,
    );
    let jb = sd_round_cone(
        sym,
        Vec3::new(0.12, -0.05, 0.34),
        Vec3::new(0.35, 0.15, 0.15),
        0.072,
        0.048,
    );
    if m1.min(m2).min(g1).min(g2).min(jb) < 0.018 {
        return Material::Beard;
    }

    let lip = sd_capsule(
        sym,
        Vec3::new(0.0, 0.035, 0.455),
        Vec3::new(0.090, 0.040, 0.425),
        0.048,
    );
    if lip < 0.015 && p.z > 0.36 {
        return Material::Lips;
    }

    let crown_recede = ((p.y - 0.48).max(0.0)).powf(1.25);
    let hairline_z = 0.12 - 0.62 * crown_recede + 0.18 * (ax - 0.24).max(0.0);
    let near_ear = sd_ellipsoid(
        sym,
        Vec3::new(0.475, 0.29, -0.02),
        Vec3::new(0.085, 0.165, 0.11),
    ) < 0.0;
    if p.y > 0.08 && !near_ear && p.z < hairline_z && (p.y > 0.20 || p.z < -0.16) {
        return Material::Hair;
    }

    Material::Skin
}

/// Evaluates a point on the mid-surface of the polar-sinusoidal pleated ruff (gorguera).
#[inline]
fn ruff_surface_point(radial_t: f32, theta: f32, vertical_offset: f32) -> Vec3 {
    const PLEAT_COUNT: f32 = 16.0;
    const R_INNER: f32 = 0.23;
    const R_OUTER: f32 = 0.88;

    let base_r = R_INNER + radial_t * (R_OUTER - R_INNER);
    let r = base_r * (1.0 + 0.045 * radial_t * (2.0 * PLEAT_COUNT * theta).cos());
    let x = r * 1.06 * theta.sin();
    let z = -0.03 + r * 0.96 * theta.cos();

    let tilt_y = -0.35 - 0.24 * (base_r - R_INNER) * theta.cos() - 0.06 * radial_t * radial_t;
    let amplitude = 0.020 + 0.098 * radial_t.powf(0.85);
    let pleat_wave = amplitude * (PLEAT_COUNT * theta).sin();
    let y = tilt_y + pleat_wave + vertical_offset;

    Vec3::new(x, y, z)
}

/// Generates a closed volumetric triangle mesh for the pleated ruff with analytical normals.
fn build_pleated_ruff_mesh(mesh: &mut Mesh) {
    const ANGULAR_STEPS: usize = 224;
    const RADIAL_STEPS: usize = 18;
    const HALF_THICKNESS: f32 = 0.032;
    const PLEAT_COUNT: f32 = 16.0;

    let d_r = 0.004_f32;
    let d_t = 0.004_f32;

    let build_layer = |mesh: &mut Mesh, offset: f32, flip_normal: bool| {
        let base_idx = mesh.vertices.len();
        for r_i in 0..=RADIAL_STEPS {
            let t = (r_i as f32) / (RADIAL_STEPS as f32);
            for a_i in 0..ANGULAR_STEPS {
                let theta = 2.0 * PI * (a_i as f32) / (ANGULAR_STEPS as f32);
                let pos = ruff_surface_point(t, theta, offset);
                let p_r = ruff_surface_point((t + d_r).min(1.0), theta, offset)
                    .sub(ruff_surface_point((t - d_r).max(0.0), theta, offset));
                let p_th = ruff_surface_point(t, theta + d_t, offset)
                    .sub(ruff_surface_point(t, theta - d_t, offset));

                let mut normal = p_r.cross(p_th).normalize();
                if flip_normal {
                    normal = normal.scale(-1.0);
                }

                let wave = (PLEAT_COUNT * theta).sin();
                let trough_factor = if flip_normal { -wave } else { wave };
                let ao = (0.52 + 0.16 * t + 0.28 * trough_factor).clamp(0.28, 1.0);

                mesh.vertices.push(Vertex {
                    pos,
                    normal,
                    ao,
                    material: Material::Ruff,
                    part: 0,
                });
            }
        }

        let stride = ANGULAR_STEPS;
        for r_i in 0..RADIAL_STEPS {
            for a_i in 0..ANGULAR_STEPS {
                let a_next = (a_i + 1) % ANGULAR_STEPS;
                let v00 = base_idx + r_i * stride + a_i;
                let v01 = base_idx + r_i * stride + a_next;
                let v10 = base_idx + (r_i + 1) * stride + a_i;
                let v11 = base_idx + (r_i + 1) * stride + a_next;
                mesh.push_oriented_triangle(v00, v10, v11);
                mesh.push_oriented_triangle(v00, v11, v01);
            }
        }
    };

    build_layer(mesh, HALF_THICKNESS, false);
    build_layer(mesh, -HALF_THICKNESS, true);

    let rim_base = mesh.vertices.len();
    for a_i in 0..ANGULAR_STEPS {
        let theta = 2.0 * PI * (a_i as f32) / (ANGULAR_STEPS as f32);
        let top_p = ruff_surface_point(1.0, theta, HALF_THICKNESS);
        let bot_p = ruff_surface_point(1.0, theta, -HALF_THICKNESS);
        let outward = Vec3::new(theta.sin(), 0.08, theta.cos()).normalize();
        mesh.vertices.push(Vertex {
            pos: top_p,
            normal: outward,
            ao: 0.98,
            material: Material::Ruff,
            part: 0,
        });
        mesh.vertices.push(Vertex {
            pos: bot_p,
            normal: outward,
            ao: 0.90,
            material: Material::Ruff,
            part: 0,
        });
    }

    for a_i in 0..ANGULAR_STEPS {
        let a_next = (a_i + 1) % ANGULAR_STEPS;
        let t0 = rim_base + a_i * 2;
        let b0 = t0 + 1;
        let t1 = rim_base + a_next * 2;
        let b1 = t1 + 1;
        mesh.push_oriented_triangle(t0, b0, b1);
        mesh.push_oriented_triangle(t0, b1, t1);
    }
}
