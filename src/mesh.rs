use crate::math::Vec3;

/// Optical surface properties used for TrueColor lighting, specular highlights, and ASCII luminance.
#[derive(Clone, Copy, Debug)]
pub struct MaterialProperties {
    pub rgb: (f32, f32, f32),
    pub ascii_albedo: f32,
    pub specular: f32,
}

/// Semantic surface material identifiers controlling TrueColor palette and ASCII luminance contrast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Material {
    Skin,
    Hair,
    Beard,
    EyeDark,
    Sclera,
    Iris,
    Lips,
    Ruff,
    Doublet,
    Button,
    Whitewash,
    RoofTile,
    Timber,
    SailCloth,
    StoneBase,
    WindowDark,
    CrimsonSeal,
    ArmorSteel,
    GoldBrass,
    DonkeyGrey,
    HorseChestnut,
    Custom(u16),
}

impl Material {
    /// Returns the canonical name of a built-in material for `.mtl` export and lookup.
    pub fn name(self) -> &'static str {
        match self {
            Material::Skin => "Skin",
            Material::Hair => "Hair",
            Material::Beard => "Beard",
            Material::EyeDark => "EyeDark",
            Material::Sclera => "Sclera",
            Material::Iris => "Iris",
            Material::Lips => "Lips",
            Material::Ruff => "Ruff",
            Material::Doublet => "Doublet",
            Material::Button => "Button",
            Material::Whitewash => "Whitewash",
            Material::RoofTile => "RoofTile",
            Material::Timber => "Timber",
            Material::SailCloth => "SailCloth",
            Material::StoneBase => "StoneBase",
            Material::WindowDark => "WindowDark",
            Material::CrimsonSeal => "CrimsonSeal",
            Material::ArmorSteel => "ArmorSteel",
            Material::GoldBrass => "GoldBrass",
            Material::DonkeyGrey => "DonkeyGrey",
            Material::HorseChestnut => "HorseChestnut",
            Material::Custom(_) => "Custom",
        }
    }

    /// Resolves a `.mtl` material name to a built-in semantic material if it matches (case-insensitive).
    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_lowercase().as_str() {
            "skin" => Some(Material::Skin),
            "hair" => Some(Material::Hair),
            "beard" => Some(Material::Beard),
            "eyedark" | "eye_dark" => Some(Material::EyeDark),
            "sclera" => Some(Material::Sclera),
            "iris" => Some(Material::Iris),
            "lips" => Some(Material::Lips),
            "ruff" => Some(Material::Ruff),
            "doublet" => Some(Material::Doublet),
            "button" => Some(Material::Button),
            "whitewash" => Some(Material::Whitewash),
            "rooftile" | "roof_tile" => Some(Material::RoofTile),
            "timber" => Some(Material::Timber),
            "sailcloth" | "sail_cloth" => Some(Material::SailCloth),
            "stonebase" | "stone_base" => Some(Material::StoneBase),
            "windowdark" | "window_dark" => Some(Material::WindowDark),
            "crimsonseal" | "crimson_seal" => Some(Material::CrimsonSeal),
            "armorsteel" | "armor_steel" => Some(Material::ArmorSteel),
            "goldbrass" | "gold_brass" => Some(Material::GoldBrass),
            "donkeygrey" | "donkey_grey" => Some(Material::DonkeyGrey),
            "horsechestnut" | "horse_chestnut" => Some(Material::HorseChestnut),
            _ => None,
        }
    }

    /// Returns the base TrueColor RGB triplet for the material under warm chiaroscuro lighting.
    #[inline]
    pub fn base_rgb(self) -> (f32, f32, f32) {
        match self {
            Material::Skin => (232.0, 182.0, 142.0),
            Material::Hair => (98.0, 82.0, 72.0),
            Material::Beard => (136.0, 118.0, 102.0),
            Material::EyeDark => (26.0, 20.0, 18.0),
            Material::Sclera => (234.0, 228.0, 218.0),
            Material::Iris => (88.0, 58.0, 38.0),
            Material::Lips => (182.0, 112.0, 96.0),
            Material::Ruff => (246.0, 242.0, 230.0),
            Material::Doublet => (56.0, 56.0, 66.0),
            Material::Button => (186.0, 158.0, 98.0),
            Material::Whitewash => (242.0, 236.0, 225.0),
            Material::RoofTile => (84.0, 68.0, 58.0),
            Material::Timber => (146.0, 108.0, 72.0),
            Material::SailCloth => (212.0, 178.0, 122.0),
            Material::StoneBase => (124.0, 118.0, 108.0),
            Material::WindowDark => (32.0, 28.0, 26.0),
            Material::CrimsonSeal => (186.0, 52.0, 52.0),
            Material::ArmorSteel => (178.0, 184.0, 194.0),
            Material::GoldBrass => (218.0, 180.0, 96.0),
            Material::DonkeyGrey => (154.0, 148.0, 140.0),
            Material::HorseChestnut => (166.0, 122.0, 84.0),
            Material::Custom(_) => (188.0, 188.0, 194.0),
        }
    }

    /// Returns a luminance multiplier so distinct materials remain readable in monochrome ASCII mode.
    #[inline]
    pub fn ascii_albedo(self) -> f32 {
        match self {
            Material::Ruff | Material::Whitewash => 1.00,
            Material::GoldBrass => 0.94,
            Material::Skin => 0.92,
            Material::Button | Material::SailCloth => 0.88,
            Material::Sclera | Material::ArmorSteel => 0.84,
            Material::HorseChestnut => 0.70,
            Material::DonkeyGrey => 0.66,
            Material::Lips => 0.64,
            Material::Timber => 0.60,
            Material::StoneBase => 0.56,
            Material::CrimsonSeal => 0.54,
            Material::Beard => 0.48,
            Material::Hair | Material::RoofTile => 0.40,
            Material::Iris => 0.34,
            Material::Doublet => 0.28,
            Material::EyeDark | Material::WindowDark => 0.14,
            Material::Custom(_) => 0.82,
        }
    }

    /// Returns the specular intensity factor for Blinn-Phong highlights.
    #[inline]
    pub fn specular_strength(self) -> f32 {
        match self {
            Material::Skin => 0.16,
            Material::Ruff | Material::Whitewash => 0.20,
            Material::Button | Material::CrimsonSeal => 0.42,
            Material::ArmorSteel => 0.48,
            Material::GoldBrass => 0.54,
            Material::EyeDark => 0.58,
            Material::Sclera => 0.40,
            Material::Iris => 0.48,
            Material::SailCloth => 0.14,
            Material::Custom(_) => 0.18,
            _ => 0.06,
        }
    }

    /// Returns the full optical property bundle for a built-in material variant.
    #[inline]
    pub fn properties(self) -> MaterialProperties {
        MaterialProperties {
            rgb: self.base_rgb(),
            ascii_albedo: self.ascii_albedo(),
            specular: self.specular_strength(),
        }
    }
}

/// Stores a single precomputed 3D mesh vertex with surface normal, occlusion, material, and animation part ID.
#[derive(Clone, Copy)]
pub struct Vertex {
    pub pos: Vec3,
    pub normal: Vec3,
    pub ao: f32,
    pub material: Material,
    pub part: u8,
}

/// Stores an indexed triangle mesh representing any imported or procedural 3D sculpture.
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<[usize; 3]>,
    pub custom_materials: Vec<MaterialProperties>,
}

impl Mesh {
    /// Creates an empty mesh with preallocated vertex and triangle capacities.
    pub fn with_capacity(vertices: usize, triangles: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(triangles),
            custom_materials: Vec::new(),
        }
    }

    /// Resolves optical properties for both built-in semantic materials and custom `.mtl` entries.
    #[inline]
    pub fn resolve_material(&self, mat: Material) -> MaterialProperties {
        match mat {
            Material::Custom(idx) => self
                .custom_materials
                .get(idx as usize)
                .copied()
                .unwrap_or_else(|| mat.properties()),
            _ => mat.properties(),
        }
    }

    /// Computes the axis-aligned bounding box `(min, max)` of all vertices in the mesh.
    pub fn bounding_box(&self) -> Option<(Vec3, Vec3)> {
        let first = self.vertices.first()?.pos;
        let mut min_p = first;
        let mut max_p = first;
        for v in &self.vertices {
            min_p.x = min_p.x.min(v.pos.x);
            min_p.y = min_p.y.min(v.pos.y);
            min_p.z = min_p.z.min(v.pos.z);
            max_p.x = max_p.x.max(v.pos.x);
            max_p.y = max_p.y.max(v.pos.y);
            max_p.z = max_p.z.max(v.pos.z);
        }
        Some((min_p, max_p))
    }
}
