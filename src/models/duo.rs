use crate::math::{sd_capsule, sd_ellipsoid, sd_round_cone, smin, Vec3};
use crate::mesh::{extract_surface_net, Material, Mesh};
use crate::model::AsciiModel;
use crate::models::quijote::{append_lance_and_pennant, append_mambrino_brim, append_round_shield};
use crate::models::sancho::append_sancho_hat_brim;

const PART_STATIC: u8 = 0;
const PART_PENNANT: u8 = 1;

/// Procedural 3D diorama of Sancho Panza on his donkey (el Rucio) following Don Quixote on Rocinante.
pub struct QuijoteSanchoDuoModel;

impl AsciiModel for QuijoteSanchoDuoModel {
    /// Returns the primary CLI identifier for the Don Quixote & Sancho Panza riding duo.
    fn id(&self) -> &'static str {
        "duo"
    }

    /// Returns accepted CLI aliases for the combined diorama.
    fn aliases(&self) -> &'static [&'static str] {
        &["juntos", "cabalgata", "quijote_sancho", "rucio", "burro"]
    }

    /// Returns the human-readable title displayed in interactive terminal mode.
    fn display_name(&self) -> &'static str {
        "Don Quijote en Rocinante y Sancho en el Rucio (3D ASCII)"
    }

    /// Returns a slight pitch showcasing both full profiles riding across La Mancha.
    fn default_tilt_x(&self) -> f32 {
        0.09
    }

    /// Returns a panoramic scale framing both mounts, riders, and Don Quixote's tall lance.
    fn default_scale(&self) -> f32 {
        0.84
    }

    /// Builds the unified La Mancha procession Surface Net plus lance, shield, Mambrino brim, and Sancho's hat.
    fn build_mesh(&self) -> Mesh {
        let mut mesh = Mesh::with_capacity(44_000, 88_000);
        extract_surface_net(
            &mut mesh,
            (96, 80, 60),
            Vec3::new(-1.66, -1.14, -0.68),
            Vec3::new(1.66, 1.20, 0.68),
            PART_STATIC,
            duo_diorama_sdf,
            classify_duo_material,
        );

        // Don Quixote mounted right (x = +0.58, z = +0.06), riding toward +X.
        append_mambrino_brim(&mut mesh, Vec3::new(0.60, 0.85, 0.06), 0.60, PART_STATIC);
        append_lance_and_pennant(
            &mut mesh,
            Vec3::new(0.56, -0.34, 0.28),
            Vec3::new(0.84, 1.38, 0.28),
            0.76,
            PART_STATIC,
            PART_PENNANT,
        );
        append_round_shield(&mut mesh, Vec3::new(0.54, 0.34, -0.14), 0.20, PART_STATIC);

        // Sancho Panza mounted left on el Rucio (x = -0.74, z = -0.06), riding toward +X.
        append_sancho_hat_brim(&mut mesh, Vec3::new(-0.74, 0.43, -0.06), 0.60, PART_STATIC);

        // Rustic saddlebags (alforjas) hanging across el Rucio's flanks behind Sancho.
        mesh.push_box_z_rotated(
            Vec3::new(-0.94, -0.24, 0.14),
            Vec3::new(0.11, 0.13, 0.06),
            Vec3::new(-0.94, -0.24, 0.14),
            0.0,
            Material::Timber,
            0.88,
            PART_STATIC,
        );
        mesh.push_box_z_rotated(
            Vec3::new(-0.94, -0.24, -0.26),
            Vec3::new(0.11, 0.13, 0.06),
            Vec3::new(-0.94, -0.24, -0.26),
            0.0,
            Material::Timber,
            0.88,
            PART_STATIC,
        );

        mesh
    }

    /// Animates a gentle breeze rippling Don Quixote's lance pennant (`PART_PENNANT`).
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
        let dist = (pos.x - 0.80).abs();
        let wave = (elapsed_secs * part_speed * 3.0 - dist * 10.0).sin()
            * 0.036
            * (dist * 3.0).clamp(0.0, 1.0);
        (Vec3::new(pos.x, pos.y, pos.z + wave), normal)
    }
}

/// Evaluates the SDF of tall, lean Rocinante carrying Don Quixote in profile facing +X (`x = +0.58`).
fn rocinante_and_quijote_sdf(p: Vec3) -> f32 {
    let q = Vec3::new(p.x - 0.58, p.y, p.z - 0.06);
    let sym_z = q.z.abs();

    // Lean horse barrel, arched bony neck, elongated head, and four long slender legs.
    let barrel = sd_ellipsoid(q, Vec3::new(0.0, -0.20, 0.0), Vec3::new(0.54, 0.22, 0.21));
    let neck = sd_round_cone(
        q,
        Vec3::new(0.36, -0.04, 0.0),
        Vec3::new(0.60, 0.36, 0.0),
        0.125,
        0.080,
    );
    let head = sd_round_cone(
        q,
        Vec3::new(0.60, 0.36, 0.0),
        Vec3::new(0.84, 0.16, 0.0),
        0.088,
        0.050,
    );
    let ear = sd_round_cone(
        Vec3::new(q.x, q.y, sym_z),
        Vec3::new(0.58, 0.40, 0.045),
        Vec3::new(0.60, 0.51, 0.055),
        0.024,
        0.010,
    );
    let tail = sd_capsule(
        q,
        Vec3::new(-0.52, -0.18, 0.0),
        Vec3::new(-0.68, -0.68, 0.0),
        0.036,
    );

    // Striding front and rear legs for a dynamic walking silhouette.
    let front_leg_l = sd_capsule(
        q,
        Vec3::new(0.34, -0.32, 0.12),
        Vec3::new(0.46, -0.96, 0.12),
        0.046,
    );
    let front_leg_r = sd_capsule(
        q,
        Vec3::new(0.30, -0.32, -0.12),
        Vec3::new(0.24, -0.96, -0.12),
        0.046,
    );
    let back_leg_l = sd_capsule(
        q,
        Vec3::new(-0.36, -0.32, 0.12),
        Vec3::new(-0.46, -0.96, 0.12),
        0.050,
    );
    let back_leg_r = sd_capsule(
        q,
        Vec3::new(-0.34, -0.32, -0.12),
        Vec3::new(-0.24, -0.96, -0.12),
        0.050,
    );

    let mut horse = smin(barrel, neck, 0.07);
    horse = smin(horse, head, 0.04);
    horse = smin(horse, ear, 0.015);
    horse = smin(horse, tail, 0.03);
    horse = smin(horse, front_leg_l, 0.04);
    horse = smin(horse, front_leg_r, 0.04);
    horse = smin(horse, back_leg_l, 0.04);
    horse = smin(horse, back_leg_r, 0.04);

    // Tall, gaunt Don Quixote seated upright in the saddle facing +X.
    let torso = sd_ellipsoid(q, Vec3::new(0.0, 0.32, 0.0), Vec3::new(0.15, 0.28, 0.17));
    let rider_head = sd_ellipsoid(q, Vec3::new(0.02, 0.74, 0.0), Vec3::new(0.14, 0.17, 0.13));
    let basin_dome = sd_ellipsoid(q, Vec3::new(0.02, 0.88, 0.0), Vec3::new(0.16, 0.12, 0.15));
    let beard = sd_round_cone(
        q,
        Vec3::new(0.13, 0.64, 0.0),
        Vec3::new(0.18, 0.48, 0.0),
        0.052,
        0.014,
    );
    let lance_arm = sd_capsule(
        q,
        Vec3::new(0.02, 0.44, 0.18),
        Vec3::new(0.12, 0.24, 0.22),
        0.044,
    );
    let rider_leg = sd_capsule(
        Vec3::new(q.x, q.y, sym_z),
        Vec3::new(0.0, 0.04, 0.19),
        Vec3::new(0.08, -0.44, 0.23),
        0.052,
    );

    let mut rider = smin(torso, rider_head, 0.04);
    rider = smin(rider, basin_dome, 0.02);
    rider = smin(rider, beard, 0.02);
    rider = smin(rider, lance_arm, 0.03);
    rider = smin(rider, rider_leg, 0.04);

    smin(horse, rider, 0.04)
}

/// Evaluates the SDF of sturdy donkey (el Rucio) with long upright ears carrying Sancho Panza (`x = -0.74`).
fn rucio_and_sancho_sdf(p: Vec3) -> f32 {
    let q = Vec3::new(p.x + 0.74, p.y, p.z + 0.06);
    let sym_z = q.z.abs();

    // Compact sturdy donkey barrel, thick neck, blunt muzzle, and unmistakable LONG donkey ears.
    let barrel = sd_ellipsoid(q, Vec3::new(0.0, -0.44, 0.0), Vec3::new(0.42, 0.22, 0.23));
    let neck = sd_round_cone(
        q,
        Vec3::new(0.28, -0.32, 0.0),
        Vec3::new(0.45, -0.04, 0.0),
        0.135,
        0.095,
    );
    let head = sd_round_cone(
        q,
        Vec3::new(0.45, -0.04, 0.0),
        Vec3::new(0.66, -0.18, 0.0),
        0.105,
        0.072,
    );
    // Signature long upright donkey ears angling slightly forward-upward.
    let donkey_ear = sd_round_cone(
        Vec3::new(q.x, q.y, sym_z),
        Vec3::new(0.44, 0.03, 0.060),
        Vec3::new(0.50, 0.30, 0.135),
        0.035,
        0.015,
    );
    let tail = sd_capsule(
        q,
        Vec3::new(-0.42, -0.42, 0.0),
        Vec3::new(-0.54, -0.76, 0.0),
        0.032,
    );

    let front_leg_l = sd_capsule(
        q,
        Vec3::new(0.24, -0.54, 0.12),
        Vec3::new(0.32, -0.96, 0.12),
        0.056,
    );
    let front_leg_r = sd_capsule(
        q,
        Vec3::new(0.22, -0.54, -0.12),
        Vec3::new(0.18, -0.96, -0.12),
        0.056,
    );
    let back_leg_l = sd_capsule(
        q,
        Vec3::new(-0.26, -0.54, 0.12),
        Vec3::new(-0.34, -0.96, 0.12),
        0.058,
    );
    let back_leg_r = sd_capsule(
        q,
        Vec3::new(-0.24, -0.54, -0.12),
        Vec3::new(-0.18, -0.96, -0.12),
        0.058,
    );

    let mut donkey = smin(barrel, neck, 0.06);
    donkey = smin(donkey, head, 0.04);
    donkey = smin(donkey, donkey_ear, 0.02);
    donkey = smin(donkey, tail, 0.025);
    donkey = smin(donkey, front_leg_l, 0.04);
    donkey = smin(donkey, front_leg_r, 0.04);
    donkey = smin(donkey, back_leg_l, 0.04);
    donkey = smin(donkey, back_leg_r, 0.04);

    // Rotund, jolly Sancho Panza seated squarely on el Rucio facing +X.
    let belly = sd_ellipsoid(q, Vec3::new(0.02, -0.05, 0.0), Vec3::new(0.26, 0.25, 0.27));
    let head_s = sd_ellipsoid(q, Vec3::new(0.0, 0.29, 0.0), Vec3::new(0.16, 0.16, 0.16));
    let hat_crown = sd_ellipsoid(q, Vec3::new(0.0, 0.45, 0.0), Vec3::new(0.16, 0.12, 0.16));
    let arm_s = sd_capsule(
        Vec3::new(q.x, q.y, sym_z),
        Vec3::new(0.0, 0.08, 0.24),
        Vec3::new(0.22, -0.10, 0.20),
        0.060,
    );
    let leg_s = sd_capsule(
        Vec3::new(q.x, q.y, sym_z),
        Vec3::new(0.02, -0.22, 0.22),
        Vec3::new(0.10, -0.64, 0.26),
        0.072,
    );

    let mut sancho = smin(belly, head_s, 0.06);
    sancho = smin(sancho, hat_crown, 0.025);
    sancho = smin(sancho, arm_s, 0.04);
    sancho = smin(sancho, leg_s, 0.04);

    smin(donkey, sancho, 0.04)
}

/// Evaluates the combined procession SDF including both riders, mounts, and the La Mancha ridge base.
fn duo_diorama_sdf(p: Vec3) -> f32 {
    let bound = sd_ellipsoid(p, Vec3::new(0.0, -0.04, 0.0), Vec3::new(1.64, 1.20, 0.66));
    if bound > 0.16 {
        return bound;
    }

    let quijote_group = rocinante_and_quijote_sdf(p);
    let sancho_group = rucio_and_sancho_sdf(p);
    let ridge = sd_ellipsoid(p, Vec3::new(-0.04, -1.03, 0.0), Vec3::new(1.44, 0.10, 0.48));

    smin(quijote_group.min(sancho_group), ridge, 0.04)
}

/// Assigns coat, armor, brass helmet, crimson sash, felt hat, and linen materials across the diorama.
fn classify_duo_material(p: Vec3) -> Material {
    if p.y < -0.95 {
        return Material::StoneBase;
    }

    if p.x > -0.10 {
        // Don Quixote & Rocinante (right side).
        if p.y > 0.79 {
            return Material::GoldBrass;
        }
        if p.y > 0.54 && p.x < 0.82 {
            if p.y < 0.64 && p.x > 0.66 {
                return Material::Beard;
            }
            return Material::Skin;
        }
        if p.y > 0.04 && p.x > 0.36 && p.x < 0.84 {
            let sash = (p.y - 0.32) - 0.7 * (p.x - 0.58);
            if sash.abs() < 0.065 && p.z > 0.08 {
                return Material::CrimsonSeal;
            }
            return Material::ArmorSteel;
        }
        if p.x < 0.06 {
            return Material::Hair;
        }
        return Material::HorseChestnut;
    }

    // Sancho Panza & el Rucio (left side).
    if p.y > 0.38 {
        return Material::RoofTile;
    }
    if p.y > 0.15 && p.x > -0.96 && p.x < -0.52 {
        if p.y < 0.24 && p.x > -0.66 {
            return Material::Beard;
        }
        return Material::Skin;
    }
    if p.y > -0.25 && p.x > -1.02 && p.x < -0.46 {
        if (p.y + 0.10).abs() < 0.05 {
            return Material::Timber;
        }
        if (p.x + 0.74).abs() > 0.09 {
            return Material::RoofTile;
        }
        return Material::Whitewash;
    }
    Material::DonkeyGrey
}
