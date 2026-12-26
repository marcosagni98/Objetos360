use std::f32::consts::PI;

use crate::math::Vec3;
use crate::mesh::{Material, Mesh, Vertex};
use crate::model::AsciiModel;

const PART_STATIC: u8 = 0;
const PART_SAILS: u8 = 1;

const HUB_Y: f32 = 0.44;
const HUB_Z: f32 = 0.56;
const HUB_PIVOT: Vec3 = Vec3::new(0.0, HUB_Y, HUB_Z);

/// Procedural 3D La Mancha windmill (Consuegra / Campo de Criptana) with rotating wooden lattice sails.
pub struct WindmillModel;

impl AsciiModel for WindmillModel {
    /// Returns the primary CLI identifier for the La Mancha windmill.
    fn id(&self) -> &'static str {
        "molino"
    }

    /// Returns accepted CLI aliases for the windmill model.
    fn aliases(&self) -> &'static [&'static str] {
        &["windmill", "molinos"]
    }

    /// Returns the human-readable title displayed in interactive terminal mode.
    fn display_name(&self) -> &'static str {
        "Molino de La Mancha (3D ASCII)"
    }

    /// Returns a slight upward viewing pitch that showcases the conical cap and full sail span.
    fn default_tilt_x(&self) -> f32 {
        0.08
    }

    /// Returns a balanced projection scale so the rotating 4-blade span stays cleanly framed.
    fn default_scale(&self) -> f32 {
        0.98
    }

    /// Builds the complete architectural windmill tower, conical cap, steering beam, and four lattice sails.
    fn build_mesh(&self) -> Mesh {
        let mut mesh = Mesh::with_capacity(14_000, 26_000);
        build_foundation_and_tower(&mut mesh);
        build_conical_cap_and_beam(&mut mesh);
        build_door_and_ventanucos(&mut mesh);
        build_windshaft_and_sails(&mut mesh);
        mesh
    }

    /// Rotates sail assembly vertices (`PART_SAILS`) continuously around the windshaft hub axis.
    #[inline]
    fn animate_part(
        &self,
        part: u8,
        pos: Vec3,
        normal: Vec3,
        elapsed_secs: f32,
        part_speed: f32,
    ) -> (Vec3, Vec3) {
        if part != PART_SAILS || (elapsed_secs * part_speed).abs() < 1e-6 {
            return (pos, normal);
        }
        let angle = -elapsed_secs * part_speed;
        let (sin_a, cos_a) = angle.sin_cos();
        let rel = pos.sub(HUB_PIVOT).rotate_z(sin_a, cos_a);
        (rel.add(HUB_PIVOT), normal.rotate_z(sin_a, cos_a))
    }
}

/// Builds the stone plinth and slightly tapered whitewashed cylindrical tower with subtle masonry relief.
fn build_foundation_and_tower(mesh: &mut Mesh) {
    // Low circular Manchurian stone base plinth.
    mesh.push_frustum_segment(
        Vec3::new(0.0, -1.10, 0.0),
        Vec3::new(0.0, -0.96, 0.0),
        0.58,
        0.54,
        48,
        Material::StoneBase,
        0.92,
        PART_STATIC,
    );

    // Multi-ring whitewashed tower body (r = 0.49 at base tapering to r = 0.43 beneath the cap).
    const RINGS: usize = 20;
    const SEGS: usize = 56;
    let y_bot = -0.96_f32;
    let y_top = 0.36_f32;

    let base_idx = mesh.vertices.len();
    for r_i in 0..=RINGS {
        let t = (r_i as f32) / (RINGS as f32);
        let y = y_bot + t * (y_top - y_bot);
        let radius = 0.49 - 0.06 * t;
        // Subtle vertical ambient occlusion darkening under the overhanging eaves and at ground contact.
        let ao = if t > 0.88 {
            0.72 + (1.0 - t) * 2.0
        } else if t < 0.08 {
            0.84 + t * 2.0
        } else {
            0.98
        };

        for s_i in 0..SEGS {
            let theta = 2.0 * PI * (s_i as f32) / (SEGS as f32);
            let (sin_t, cos_t) = theta.sin_cos();
            let pos = Vec3::new(radius * sin_t, y, radius * cos_t);
            let normal = Vec3::new(sin_t, 0.045, cos_t).normalize();
            mesh.vertices.push(Vertex {
                pos,
                normal,
                ao,
                material: Material::Whitewash,
                part: PART_STATIC,
            });
        }
    }

    for r_i in 0..RINGS {
        for s_i in 0..SEGS {
            let s_next = (s_i + 1) % SEGS;
            let v00 = base_idx + r_i * SEGS + s_i;
            let v01 = base_idx + r_i * SEGS + s_next;
            let v10 = base_idx + (r_i + 1) * SEGS + s_i;
            let v11 = base_idx + (r_i + 1) * SEGS + s_next;
            mesh.push_oriented_triangle(v00, v01, v11);
            mesh.push_oriented_triangle(v00, v11, v10);
        }
    }

    // Timber cornice collar ring sitting between the whitewashed wall and the revolving cap.
    mesh.push_frustum_segment(
        Vec3::new(0.0, 0.32, 0.0),
        Vec3::new(0.0, 0.37, 0.0),
        0.46,
        0.46,
        48,
        Material::Timber,
        0.82,
        PART_STATIC,
    );
}

/// Builds the steep conical roof cap (caperuza), pointed finial, and rear steering beam (palo de gobierno).
fn build_conical_cap_and_beam(mesh: &mut Mesh) {
    // Overhanging conical slate/timber cap.
    mesh.push_frustum_segment(
        Vec3::new(0.0, 0.36, 0.0),
        Vec3::new(0.0, 1.00, 0.0),
        0.50,
        0.025,
        56,
        Material::RoofTile,
        0.95,
        PART_STATIC,
    );

    // Finial crest at apex.
    mesh.push_frustum_segment(
        Vec3::new(0.0, 0.99, 0.0),
        Vec3::new(0.0, 1.12, 0.0),
        0.022,
        0.010,
        16,
        Material::Timber,
        0.96,
        PART_STATIC,
    );

    // Rear steering beam (palo de gobierno) angling down behind the tower into the wind.
    mesh.push_frustum_segment(
        Vec3::new(0.0, 0.42, -0.34),
        Vec3::new(0.0, -0.92, -1.04),
        0.044,
        0.032,
        16,
        Material::Timber,
        0.88,
        PART_STATIC,
    );
}

/// Builds the recessed timber doorway and characteristic upper La Mancha lookouts (ventanucos).
fn build_door_and_ventanucos(mesh: &mut Mesh) {
    // Timber doorway frame and dark recessed entrance facing front-right (~22 degrees).
    let door_angle = 0.38_f32;
    let (sin_d, cos_d) = door_angle.sin_cos();
    let r_door = 0.475;
    let door_center = Vec3::new(r_door * sin_d, -0.74, r_door * cos_d);

    // Door jambs and lintel built in local space then oriented tangentially onto the tower wall.
    let push_wall_rect = |mesh: &mut Mesh, angle: f32, y_c: f32, radius: f32, w: f32, h: f32, t: f32, mat: Material| {
        let (sa, ca) = angle.sin_cos();
        let tangent = Vec3::new(ca, 0.0, -sa);
        let normal = Vec3::new(sa, 0.0, ca);
        let center = Vec3::new(radius * sa, y_c, radius * ca);

        let hw = w * 0.5;
        let hh = h * 0.5;
        let corners = [
            center.add(tangent.scale(-hw)).add(Vec3::new(0.0, -hh, 0.0)).add(normal.scale(t)),
            center.add(tangent.scale(hw)).add(Vec3::new(0.0, -hh, 0.0)).add(normal.scale(t)),
            center.add(tangent.scale(hw)).add(Vec3::new(0.0, hh, 0.0)).add(normal.scale(t)),
            center.add(tangent.scale(-hw)).add(Vec3::new(0.0, hh, 0.0)).add(normal.scale(t)),
        ];
        let base = mesh.vertices.len();
        for pos in corners {
            mesh.vertices.push(Vertex {
                pos,
                normal,
                ao: 0.72,
                material: mat,
                part: PART_STATIC,
            });
        }
        mesh.push_oriented_triangle(base, base + 1, base + 2);
        mesh.push_oriented_triangle(base, base + 2, base + 3);
    };

    // Door frame + dark door panel.
    let _ = door_center;
    push_wall_rect(mesh, door_angle, -0.73, 0.478, 0.24, 0.42, 0.016, Material::Timber);
    push_wall_rect(mesh, door_angle, -0.74, 0.478, 0.18, 0.36, 0.024, Material::WindowDark);

    // Classic upper ventanucos distributed around the upper masonry ring.
    let window_angles: [f32; 5] = [-1.45, -0.65, 0.52, 1.38, 2.55];
    for ang in window_angles {
        push_wall_rect(mesh, ang, 0.14, 0.440, 0.115, 0.135, 0.016, Material::Timber);
        push_wall_rect(mesh, ang, 0.14, 0.440, 0.082, 0.100, 0.024, Material::WindowDark);
    }

    // Mid-height small ventilation slot on opposite flank.
    push_wall_rect(mesh, -1.05, -0.32, 0.462, 0.095, 0.115, 0.018, Material::WindowDark);
}

/// Builds the protruding oak windshaft, hub cap, and four iconic La Mancha wooden lattice sails (aspas).
fn build_windshaft_and_sails(mesh: &mut Mesh) {
    // Horizontal oak windshaft emerging from the cap front face.
    mesh.push_frustum_segment(
        Vec3::new(0.0, HUB_Y, 0.34),
        Vec3::new(0.0, HUB_Y, HUB_Z + 0.08),
        0.072,
        0.064,
        24,
        Material::Timber,
        0.92,
        PART_SAILS,
    );

    // Hub boss cap accent at front of windshaft.
    mesh.push_frustum_segment(
        Vec3::new(0.0, HUB_Y, HUB_Z + 0.07),
        Vec3::new(0.0, HUB_Y, HUB_Z + 0.12),
        0.068,
        0.042,
        24,
        Material::CrimsonSeal,
        0.96,
        PART_SAILS,
    );

    // Four diagonal blades at 45, 135, 225, and 315 degrees for immediate iconic X silhouette at t=0.
    let sail_len = 1.06_f32;
    let sail_start = 0.22_f32;
    let lattice_width = 0.24_f32;
    let sail_z = HUB_Z + 0.02;

    for i in 0..4 {
        let angle = (PI * 0.25) + (i as f32) * (PI * 0.5);

        // Central heavy oak spar (palo) running from hub to tip.
        mesh.push_box_z_rotated(
            Vec3::new(0.0, HUB_Y + sail_len * 0.5, sail_z),
            Vec3::new(0.028, sail_len * 0.5, 0.024),
            HUB_PIVOT,
            angle,
            Material::Timber,
            0.94,
            PART_SAILS,
        );

        // Trailing outer longitudinal rail forming the classic asymmetric La Mancha lattice.
        let rail_x = lattice_width;
        let rail_span = sail_len - sail_start;
        mesh.push_box_z_rotated(
            Vec3::new(rail_x, HUB_Y + sail_start + rail_span * 0.5, sail_z),
            Vec3::new(0.015, rail_span * 0.5, 0.015),
            HUB_PIVOT,
            angle,
            Material::Timber,
            0.90,
            PART_SAILS,
        );

        // Inner mid-rail splitting the wooden lattice.
        mesh.push_box_z_rotated(
            Vec3::new(rail_x * 0.52, HUB_Y + sail_start + rail_span * 0.5, sail_z),
            Vec3::new(0.012, rail_span * 0.5, 0.012),
            HUB_PIVOT,
            angle,
            Material::Timber,
            0.88,
            PART_SAILS,
        );

        // Seven horizontal oak cross-rungs (teleras).
        const RUNGS: usize = 7;
        for r_i in 0..=RUNGS {
            let ry = HUB_Y + sail_start + (r_i as f32) * (rail_span / (RUNGS as f32));
            mesh.push_box_z_rotated(
                Vec3::new(rail_x * 0.5, ry, sail_z),
                Vec3::new(rail_x * 0.5 + 0.018, 0.014, 0.015),
                HUB_PIVOT,
                angle,
                Material::Timber,
                0.90,
                PART_SAILS,
            );
        }

        // Tensioned raw linen sail cloth panel (vela) laced across the lattice bays.
        mesh.push_box_z_rotated(
            Vec3::new(rail_x * 0.52, HUB_Y + sail_start + rail_span * 0.5, sail_z - 0.008),
            Vec3::new(rail_x * 0.45, rail_span * 0.48, 0.007),
            HUB_PIVOT,
            angle,
            Material::SailCloth,
            0.96,
            PART_SAILS,
        );
    }
}
