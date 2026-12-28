use std::path::Path;

use crate::math::Vec3;
use crate::mesh::Mesh;
use crate::model::AsciiModel;
use crate::obj::{load_obj_from_str, load_obj_mesh};

const WINDMILL_HUB_PIVOT: Vec3 = Vec3::new(0.0, 0.44, 0.56);

/// Identifies optional per-part procedural animation attached to an OBJ-backed sculpture.
#[derive(Clone, Copy)]
enum PartAnimation {
    None,
    WindmillSails,
    QuijotePennant,
    DuoPennant,
}

/// Registered 3D sculpture backed by Wavefront `.obj` + `.mtl` assets with optional part animation.
pub struct CatalogModel {
    id: &'static str,
    aliases: &'static [&'static str],
    display_name: &'static str,
    default_tilt_x: f32,
    default_scale: f32,
    asset_path: &'static str,
    embedded_obj: &'static str,
    embedded_mtl: &'static str,
    animation: PartAnimation,
}

impl AsciiModel for CatalogModel {
    /// Returns the primary CLI identifier used with `--model <id>`.
    fn id(&self) -> &'static str {
        self.id
    }

    /// Returns accepted CLI aliases for this sculpture.
    fn aliases(&self) -> &'static [&'static str] {
        self.aliases
    }

    /// Returns the human-readable title displayed in the terminal status bar.
    fn display_name(&self) -> &'static str {
        self.display_name
    }

    /// Returns the default X-axis pitch tilt in radians.
    fn default_tilt_x(&self) -> f32 {
        self.default_tilt_x
    }

    /// Returns the default projection scale factor for this sculpture.
    fn default_scale(&self) -> f32 {
        self.default_scale
    }

    /// Loads the indexed triangle mesh from the `.obj` + `.mtl` asset on disk or embedded fallback.
    fn build_mesh(&self) -> Mesh {
        let disk_path = Path::new(self.asset_path);
        if disk_path.exists() {
            if let Ok(mesh) = load_obj_mesh(disk_path) {
                return mesh;
            }
        }
        load_obj_from_str(self.embedded_obj, Some(self.embedded_mtl)).unwrap_or_else(|err| {
            eprintln!("Failed to load embedded OBJ '{}': {}", self.id, err);
            std::process::exit(1);
        })
    }

    /// Applies optional per-part animation (rotating windmill sails or fluttering pennants) to `part == 1`.
    #[inline]
    fn animate_part(
        &self,
        part: u8,
        pos: Vec3,
        normal: Vec3,
        elapsed_secs: f32,
        part_speed: f32,
    ) -> (Vec3, Vec3) {
        if part != 1 || (elapsed_secs * part_speed).abs() < 1e-6 {
            return (pos, normal);
        }
        match self.animation {
            PartAnimation::None => (pos, normal),
            PartAnimation::WindmillSails => {
                let angle = -elapsed_secs * part_speed;
                let (sin_a, cos_a) = angle.sin_cos();
                let rel = pos.sub(WINDMILL_HUB_PIVOT).rotate_z(sin_a, cos_a);
                (rel.add(WINDMILL_HUB_PIVOT), normal.rotate_z(sin_a, cos_a))
            }
            PartAnimation::QuijotePennant => {
                let dist = (pos.x - 0.62).abs();
                let wave = (elapsed_secs * part_speed * 3.2 - dist * 9.0).sin()
                    * 0.045
                    * (dist * 2.4).clamp(0.0, 1.0);
                (Vec3::new(pos.x, pos.y, pos.z + wave), normal)
            }
            PartAnimation::DuoPennant => {
                let dist = (pos.x - 0.80).abs();
                let wave = (elapsed_secs * part_speed * 3.0 - dist * 10.0).sin()
                    * 0.036
                    * (dist * 3.0).clamp(0.0, 1.0);
                (Vec3::new(pos.x, pos.y, pos.z + wave), normal)
            }
        }
    }
}

/// Returns instances of all registered OBJ-backed 3D sculptures for CLI discovery and dispatch.
pub fn all_models() -> Vec<Box<dyn AsciiModel>> {
    vec![
        Box::new(CatalogModel {
            id: "cervantes",
            aliases: &["busto", "bust"],
            display_name: "Miguel de Cervantes (3D OBJ)",
            default_tilt_x: 0.16,
            default_scale: 1.18,
            asset_path: "assets/cervantes.obj",
            embedded_obj: include_str!("../assets/cervantes.obj"),
            embedded_mtl: include_str!("../assets/cervantes.mtl"),
            animation: PartAnimation::None,
        }),
        Box::new(CatalogModel {
            id: "molino",
            aliases: &["windmill", "molinos"],
            display_name: "Molino de La Mancha (3D OBJ)",
            default_tilt_x: 0.08,
            default_scale: 0.98,
            asset_path: "assets/molino.obj",
            embedded_obj: include_str!("../assets/molino.obj"),
            embedded_mtl: include_str!("../assets/molino.mtl"),
            animation: PartAnimation::WindmillSails,
        }),
        Box::new(CatalogModel {
            id: "quijote",
            aliases: &["donquijote", "don_quijote", "caballero"],
            display_name: "Don Quijote de La Mancha (3D OBJ)",
            default_tilt_x: 0.10,
            default_scale: 1.04,
            asset_path: "assets/quijote.obj",
            embedded_obj: include_str!("../assets/quijote.obj"),
            embedded_mtl: include_str!("../assets/quijote.mtl"),
            animation: PartAnimation::QuijotePennant,
        }),
        Box::new(CatalogModel {
            id: "sancho",
            aliases: &["sanchopanza", "sancho_panza", "escudero"],
            display_name: "Sancho Panza (3D OBJ)",
            default_tilt_x: 0.12,
            default_scale: 1.14,
            asset_path: "assets/sancho.obj",
            embedded_obj: include_str!("../assets/sancho.obj"),
            embedded_mtl: include_str!("../assets/sancho.mtl"),
            animation: PartAnimation::None,
        }),
        Box::new(CatalogModel {
            id: "duo",
            aliases: &["juntos", "cabalgata", "quijote_sancho", "rucio", "burro"],
            display_name: "Don Quijote en Rocinante y Sancho en el Rucio (3D OBJ)",
            default_tilt_x: 0.09,
            default_scale: 0.84,
            asset_path: "assets/duo.obj",
            embedded_obj: include_str!("../assets/duo.obj"),
            embedded_mtl: include_str!("../assets/duo.mtl"),
            animation: PartAnimation::DuoPennant,
        }),
    ]
}

/// Resolves a registered model by its primary CLI identifier or any accepted alias (case-insensitive).
pub fn find_model(query: &str) -> Option<Box<dyn AsciiModel>> {
    let needle = query.trim().to_ascii_lowercase();
    for model in all_models() {
        if model.id() == needle || model.aliases().iter().any(|&alias| alias == needle) {
            return Some(model);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verifies that all five migrated catalog models load cleanly from embedded OBJ/MTL assets.
    #[test]
    fn all_migrated_models_load_with_geometry_and_animation_parts() {
        let models = all_models();
        assert_eq!(models.len(), 5);

        for model in models {
            let mesh = model.build_mesh();
            assert!(!mesh.vertices.is_empty(), "{} missing vertices", model.id());
            assert!(!mesh.indices.is_empty(), "{} missing triangles", model.id());
            if matches!(model.id(), "molino" | "quijote" | "duo") {
                assert!(
                    mesh.vertices.iter().any(|v| v.part == 1),
                    "{} missing animated part_1 group",
                    model.id()
                );
            }
        }
    }
}
