use crate::math::Vec3;

/// Semantic surface material identifiers controlling TrueColor palette and ASCII luminance contrast.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum Material {
    Skin = 0,
    Hair = 1,
    Beard = 2,
    EyeDark = 3,
    Lips = 4,
    Ruff = 5,
    Doublet = 6,
    Button = 7,
    Whitewash = 8,
    RoofTile = 9,
    Timber = 10,
    SailCloth = 11,
    StoneBase = 12,
    WindowDark = 13,
    CrimsonSeal = 14,
    ArmorSteel = 15,
    GoldBrass = 16,
    DonkeyGrey = 17,
    HorseChestnut = 18,
}

impl Material {
    /// Returns the base TrueColor RGB triplet for the material under warm chiaroscuro lighting.
    #[inline]
    pub fn base_rgb(self) -> (f32, f32, f32) {
        match self {
            Material::Skin => (232.0, 182.0, 142.0),
            Material::Hair => (98.0, 82.0, 72.0),
            Material::Beard => (136.0, 118.0, 102.0),
            Material::EyeDark => (42.0, 32.0, 28.0),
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
            Material::ArmorSteel => 0.84,
            Material::HorseChestnut => 0.70,
            Material::DonkeyGrey => 0.66,
            Material::Lips => 0.64,
            Material::Timber => 0.60,
            Material::StoneBase => 0.56,
            Material::CrimsonSeal => 0.54,
            Material::Beard => 0.48,
            Material::Hair | Material::RoofTile => 0.40,
            Material::Doublet => 0.28,
            Material::EyeDark | Material::WindowDark => 0.16,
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
            Material::EyeDark => 0.35,
            Material::SailCloth => 0.14,
            _ => 0.06,
        }
    }

    /// Converts a compact byte index back into a typed material variant.
    #[inline]
    pub fn from_u8(idx: u8) -> Self {
        match idx {
            0 => Material::Skin,
            1 => Material::Hair,
            2 => Material::Beard,
            3 => Material::EyeDark,
            4 => Material::Lips,
            5 => Material::Ruff,
            6 => Material::Doublet,
            7 => Material::Button,
            8 => Material::Whitewash,
            9 => Material::RoofTile,
            10 => Material::Timber,
            11 => Material::SailCloth,
            12 => Material::StoneBase,
            13 => Material::WindowDark,
            14 => Material::CrimsonSeal,
            15 => Material::ArmorSteel,
            16 => Material::GoldBrass,
            17 => Material::DonkeyGrey,
            _ => Material::HorseChestnut,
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

/// Stores an indexed triangle mesh representing any procedural 3D ASCII sculpture.
pub struct Mesh {
    pub vertices: Vec<Vertex>,
    pub indices: Vec<[usize; 3]>,
}

impl Mesh {
    /// Creates an empty mesh with preallocated vertex and triangle capacities.
    pub fn with_capacity(vertices: usize, triangles: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(triangles),
        }
    }

    /// Appends a triangle while enforcing counter-clockwise outward winding against vertex normals.
    pub fn push_oriented_triangle(&mut self, i0: usize, i1: usize, i2: usize) {
        let p0 = self.vertices[i0].pos;
        let p1 = self.vertices[i1].pos;
        let p2 = self.vertices[i2].pos;
        let face_normal = p1.sub(p0).cross(p2.sub(p0));
        let avg_normal = self.vertices[i0]
            .normal
            .add(self.vertices[i1].normal)
            .add(self.vertices[i2].normal);
        if face_normal.dot(avg_normal) >= 0.0 {
            self.indices.push([i0, i1, i2]);
        } else {
            self.indices.push([i0, i2, i1]);
        }
    }

    /// Appends an axis-aligned solid box translated and optionally rotated around the Z axis.
    #[allow(clippy::too_many_arguments)]
    pub fn push_box_z_rotated(
        &mut self,
        center: Vec3,
        half_extents: Vec3,
        pivot: Vec3,
        angle_z: f32,
        material: Material,
        ao: f32,
        part: u8,
    ) {
        let (sin_z, cos_z) = angle_z.sin_cos();
        let xform_p = |local: Vec3| -> Vec3 {
            let rel = local.sub(pivot).rotate_z(sin_z, cos_z);
            rel.add(pivot)
        };
        let xform_n = |n: Vec3| -> Vec3 { n.rotate_z(sin_z, cos_z).normalize() };

        let hx = half_extents.x;
        let hy = half_extents.y;
        let hz = half_extents.z;

        let faces: [([Vec3; 4], Vec3); 6] = [
            (
                [
                    Vec3::new(-hx, -hy, hz),
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(hx, hy, hz),
                    Vec3::new(-hx, hy, hz),
                ],
                Vec3::new(0.0, 0.0, 1.0),
            ),
            (
                [
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(-hx, hy, -hz),
                    Vec3::new(hx, hy, -hz),
                ],
                Vec3::new(0.0, 0.0, -1.0),
            ),
            (
                [
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(hx, hy, -hz),
                    Vec3::new(hx, hy, hz),
                ],
                Vec3::new(1.0, 0.0, 0.0),
            ),
            (
                [
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(-hx, -hy, hz),
                    Vec3::new(-hx, hy, hz),
                    Vec3::new(-hx, hy, -hz),
                ],
                Vec3::new(-1.0, 0.0, 0.0),
            ),
            (
                [
                    Vec3::new(-hx, hy, hz),
                    Vec3::new(hx, hy, hz),
                    Vec3::new(hx, hy, -hz),
                    Vec3::new(-hx, hy, -hz),
                ],
                Vec3::new(0.0, 1.0, 0.0),
            ),
            (
                [
                    Vec3::new(-hx, -hy, -hz),
                    Vec3::new(hx, -hy, -hz),
                    Vec3::new(hx, -hy, hz),
                    Vec3::new(-hx, -hy, hz),
                ],
                Vec3::new(0.0, -1.0, 0.0),
            ),
        ];

        for (corners, raw_n) in faces {
            let n = xform_n(raw_n);
            let base = self.vertices.len();
            for c in corners {
                self.vertices.push(Vertex {
                    pos: xform_p(center.add(c)),
                    normal: n,
                    ao,
                    material,
                    part,
                });
            }
            self.push_oriented_triangle(base, base + 1, base + 2);
            self.push_oriented_triangle(base, base + 2, base + 3);
        }
    }

    /// Appends a tapered cylindrical frustum oriented along an arbitrary segment from `a` to `b`.
    #[allow(clippy::too_many_arguments)]
    pub fn push_frustum_segment(
        &mut self,
        a: Vec3,
        b: Vec3,
        r_a: f32,
        r_b: f32,
        segments: usize,
        material: Material,
        ao: f32,
        part: u8,
    ) {
        use std::f32::consts::PI;

        let axis = b.sub(a);
        let len = axis.length();
        if len < 1e-5 || segments < 3 {
            return;
        }
        let dir = axis.scale(1.0 / len);
        let ref_up = if dir.y.abs() < 0.9 {
            Vec3::new(0.0, 1.0, 0.0)
        } else {
            Vec3::new(1.0, 0.0, 0.0)
        };
        let u = dir.cross(ref_up).normalize();
        let v = dir.cross(u).normalize();
        let slope = (r_a - r_b) / len;

        let base = self.vertices.len();
        for i in 0..segments {
            let theta = 2.0 * PI * (i as f32) / (segments as f32);
            let (sin_t, cos_t) = theta.sin_cos();
            let radial = u.scale(cos_t).add(v.scale(sin_t));
            let normal = radial.add(dir.scale(slope)).normalize();

            self.vertices.push(Vertex {
                pos: a.add(radial.scale(r_a)),
                normal,
                ao,
                material,
                part,
            });
            self.vertices.push(Vertex {
                pos: b.add(radial.scale(r_b)),
                normal,
                ao,
                material,
                part,
            });
        }

        for i in 0..segments {
            let next = (i + 1) % segments;
            let a0 = base + i * 2;
            let b0 = a0 + 1;
            let a1 = base + next * 2;
            let b1 = a1 + 1;
            self.push_oriented_triangle(a0, a1, b1);
            self.push_oriented_triangle(a0, b1, b0);
        }

        // End caps when radii are non-zero.
        if r_a > 1e-4 {
            let center_idx = self.vertices.len();
            let cap_n = dir.scale(-1.0);
            self.vertices.push(Vertex {
                pos: a,
                normal: cap_n,
                ao: ao * 0.9,
                material,
                part,
            });
            let ring_start = self.vertices.len();
            for i in 0..segments {
                let theta = 2.0 * PI * (i as f32) / (segments as f32);
                let radial = u.scale(theta.cos()).add(v.scale(theta.sin()));
                self.vertices.push(Vertex {
                    pos: a.add(radial.scale(r_a)),
                    normal: cap_n,
                    ao: ao * 0.9,
                    material,
                    part,
                });
            }
            for i in 0..segments {
                let next = (i + 1) % segments;
                self.push_oriented_triangle(center_idx, ring_start + next, ring_start + i);
            }
        }

        if r_b > 1e-4 {
            let center_idx = self.vertices.len();
            let cap_n = dir;
            self.vertices.push(Vertex {
                pos: b,
                normal: cap_n,
                ao,
                material,
                part,
            });
            let ring_start = self.vertices.len();
            for i in 0..segments {
                let theta = 2.0 * PI * (i as f32) / (segments as f32);
                let radial = u.scale(theta.cos()).add(v.scale(theta.sin()));
                self.vertices.push(Vertex {
                    pos: b.add(radial.scale(r_b)),
                    normal: cap_n,
                    ao,
                    material,
                    part,
                });
            }
            for i in 0..segments {
                let next = (i + 1) % segments;
                self.push_oriented_triangle(center_idx, ring_start + i, ring_start + next);
            }
        }
    }
}

/// Estimates the outward unit normal of an arbitrary SDF via central finite differences.
pub fn estimate_sdf_normal<F: Fn(Vec3) -> f32>(sdf: &F, p: Vec3) -> Vec3 {
    const EPS: f32 = 0.004;
    let dx = sdf(Vec3::new(p.x + EPS, p.y, p.z)) - sdf(Vec3::new(p.x - EPS, p.y, p.z));
    let dy = sdf(Vec3::new(p.x, p.y + EPS, p.z)) - sdf(Vec3::new(p.x, p.y - EPS, p.z));
    let dz = sdf(Vec3::new(p.x, p.y, p.z + EPS)) - sdf(Vec3::new(p.x, p.y, p.z - EPS));
    Vec3::new(dx, dy, dz).normalize()
}

/// Computes short-range ambient occlusion along a surface normal for any SDF.
pub fn compute_sdf_ao<F: Fn(Vec3) -> f32>(sdf: &F, p: Vec3, n: Vec3) -> f32 {
    let mut occlusion = 0.0;
    let mut weight = 0.55;
    for step in 1..=4 {
        let dist = 0.035 * (step as f32);
        let sample = sdf(p.add(n.scale(dist)));
        occlusion += weight * (dist - sample).max(0.0);
        weight *= 0.65;
    }
    (1.0 - occlusion * 2.6).clamp(0.32, 1.0)
}

/// Extracts a watertight triangle mesh from any SDF using Naive Surface Nets.
pub fn extract_surface_net<F, M>(
    mesh: &mut Mesh,
    dims: (usize, usize, usize),
    min_b: Vec3,
    max_b: Vec3,
    part: u8,
    sdf: F,
    classify_material: M,
) where
    F: Fn(Vec3) -> f32,
    M: Fn(Vec3) -> Material,
{
    let (nx, ny, nz) = dims;
    let step = Vec3::new(
        (max_b.x - min_b.x) / ((nx - 1) as f32),
        (max_b.y - min_b.y) / ((ny - 1) as f32),
        (max_b.z - min_b.z) / ((nz - 1) as f32),
    );

    let grid_idx = |x: usize, y: usize, z: usize| -> usize { (z * ny + y) * nx + x };
    let grid_pos = |x: usize, y: usize, z: usize| -> Vec3 {
        Vec3::new(
            min_b.x + (x as f32) * step.x,
            min_b.y + (y as f32) * step.y,
            min_b.z + (z as f32) * step.z,
        )
    };

    let mut values = vec![0.0_f32; nx * ny * nz];
    for z in 0..nz {
        for y in 0..ny {
            for x in 0..nx {
                values[grid_idx(x, y, z)] = sdf(grid_pos(x, y, z));
            }
        }
    }

    const CUBE_CORNERS: [(usize, usize, usize); 8] = [
        (0, 0, 0),
        (1, 0, 0),
        (0, 1, 0),
        (1, 1, 0),
        (0, 0, 1),
        (1, 0, 1),
        (0, 1, 1),
        (1, 1, 1),
    ];
    const CUBE_EDGES: [(usize, usize); 12] = [
        (0, 1),
        (2, 3),
        (4, 5),
        (6, 7),
        (0, 2),
        (1, 3),
        (4, 6),
        (5, 7),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];

    let cx_n = nx - 1;
    let cy_n = ny - 1;
    let cz_n = nz - 1;
    let cell_idx = |x: usize, y: usize, z: usize| -> usize { (z * cy_n + y) * cx_n + x };
    let mut cell_verts = vec![usize::MAX; cx_n * cy_n * cz_n];

    for z in 0..cz_n {
        for y in 0..cy_n {
            for x in 0..cx_n {
                let mut corner_vals = [0.0_f32; 8];
                let mut inside_count = 0;
                for (i, &(dx, dy, dz)) in CUBE_CORNERS.iter().enumerate() {
                    let v = values[grid_idx(x + dx, y + dy, z + dz)];
                    corner_vals[i] = v;
                    if v < 0.0 {
                        inside_count += 1;
                    }
                }
                if inside_count == 0 || inside_count == 8 {
                    continue;
                }

                let mut sum = Vec3::default();
                let mut crossings = 0.0_f32;
                for &(a, b) in &CUBE_EDGES {
                    let va = corner_vals[a];
                    let vb = corner_vals[b];
                    if (va < 0.0) != (vb < 0.0) {
                        let t = (va / (va - vb)).clamp(0.0, 1.0);
                        let ca = CUBE_CORNERS[a];
                        let cb = CUBE_CORNERS[b];
                        let pa = grid_pos(x + ca.0, y + ca.1, z + ca.2);
                        let pb = grid_pos(x + cb.0, y + cb.1, z + cb.2);
                        sum = sum.add(pa.add(pb.sub(pa).scale(t)));
                        crossings += 1.0;
                    }
                }

                // Project the averaged cell vertex onto the zero isosurface via two Newton steps.
                let mut p = sum.scale(1.0 / crossings);
                for _ in 0..2 {
                    let d = sdf(p);
                    let n = estimate_sdf_normal(&sdf, p);
                    p = p.sub(n.scale(d.clamp(-step.x * 0.6, step.x * 0.6)));
                }

                let normal = estimate_sdf_normal(&sdf, p);
                let ao = compute_sdf_ao(&sdf, p, normal);
                let material = classify_material(p);

                let v_idx = mesh.vertices.len();
                mesh.vertices.push(Vertex {
                    pos: p,
                    normal,
                    ao,
                    material,
                    part,
                });
                cell_verts[cell_idx(x, y, z)] = v_idx;
            }
        }
    }

    let emit_quad = |mesh: &mut Mesh, c0: usize, c1: usize, c2: usize, c3: usize| {
        if c0 != usize::MAX && c1 != usize::MAX && c2 != usize::MAX && c3 != usize::MAX {
            mesh.push_oriented_triangle(c0, c1, c2);
            mesh.push_oriented_triangle(c0, c2, c3);
        }
    };

    for z in 1..cz_n {
        for y in 1..cy_n {
            for x in 1..cx_n {
                let v0 = values[grid_idx(x, y, z)];

                if x + 1 < nx && (v0 < 0.0) != (values[grid_idx(x + 1, y, z)] < 0.0) {
                    emit_quad(
                        mesh,
                        cell_verts[cell_idx(x, y - 1, z - 1)],
                        cell_verts[cell_idx(x, y, z - 1)],
                        cell_verts[cell_idx(x, y, z)],
                        cell_verts[cell_idx(x, y - 1, z)],
                    );
                }

                if y + 1 < ny && (v0 < 0.0) != (values[grid_idx(x, y + 1, z)] < 0.0) {
                    emit_quad(
                        mesh,
                        cell_verts[cell_idx(x - 1, y, z - 1)],
                        cell_verts[cell_idx(x - 1, y, z)],
                        cell_verts[cell_idx(x, y, z)],
                        cell_verts[cell_idx(x, y, z - 1)],
                    );
                }

                if z + 1 < nz && (v0 < 0.0) != (values[grid_idx(x, y, z + 1)] < 0.0) {
                    emit_quad(
                        mesh,
                        cell_verts[cell_idx(x - 1, y - 1, z)],
                        cell_verts[cell_idx(x, y - 1, z)],
                        cell_verts[cell_idx(x, y, z)],
                        cell_verts[cell_idx(x - 1, y, z)],
                    );
                }
            }
        }
    }
}
