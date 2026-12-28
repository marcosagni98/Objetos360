use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, BufRead, BufReader, BufWriter, Write};
use std::path::{Path, PathBuf};

use crate::math::Vec3;
use crate::mesh::{Material, MaterialProperties, Mesh, Vertex};
use crate::model::AsciiModel;

type VertexCacheKey = (usize, usize, u16, u8);
type GroupedFaces = BTreeMap<(u8, String), Vec<[usize; 3]>>;

/// Loads a Wavefront `.obj` mesh (and any referenced `.mtl` libraries) from disk as an `AsciiModel`.
pub struct ObjModel {
    id: String,
    display_name: String,
    path: PathBuf,
}

impl ObjModel {
    /// Creates a new `ObjModel` pointing to the specified `.obj` file path.
    pub fn new(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("custom_obj")
            .to_string();
        let display_name = format!("{stem} (Wavefront OBJ)");
        Self {
            id: stem,
            display_name,
            path,
        }
    }
}

impl AsciiModel for ObjModel {
    /// Returns the file stem identifier for this OBJ model.
    fn id(&self) -> &str {
        &self.id
    }

    /// Returns the human-readable title displayed in the terminal status bar.
    fn display_name(&self) -> &str {
        &self.display_name
    }

    /// Parses, normalizes, and returns the indexed triangle mesh loaded from the `.obj` file.
    fn build_mesh(&self) -> Mesh {
        load_obj_mesh(&self.path).unwrap_or_else(|err| {
            eprintln!("Failed to load OBJ '{}': {}", self.path.display(), err);
            std::process::exit(1);
        })
    }
}

/// Exports any `Mesh` into paired Wavefront `.obj` and `.mtl` files with smooth normals and groups.
pub fn export_mesh_to_obj(model_name: &str, mesh: &Mesh, obj_path: &Path) -> io::Result<()> {
    if let Some(parent) = obj_path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }

    let mtl_path = obj_path.with_extension("mtl");
    let mtl_filename = mtl_path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("model.mtl");

    let mut used_materials: BTreeMap<String, MaterialProperties> = BTreeMap::new();
    for v in &mesh.vertices {
        let name = material_export_name(v.material);
        used_materials
            .entry(name)
            .or_insert_with(|| mesh.resolve_material(v.material));
    }

    write_mtl_file(&mtl_path, &used_materials)?;
    write_obj_file(obj_path, mtl_filename, model_name, mesh)?;
    Ok(())
}

/// Loads a Wavefront `.obj` file and any companion `.mtl` libraries into an indexed `Mesh`.
pub fn load_obj_mesh(obj_path: &Path) -> io::Result<Mesh> {
    let file = File::open(obj_path)?;
    let reader = BufReader::new(file);
    let base_dir = obj_path.parent().unwrap_or_else(|| Path::new("."));
    parse_obj_stream(reader, Some(base_dir), None)
}

/// Parses a Wavefront `.obj` mesh directly from in-memory OBJ and optional MTL text slices.
pub fn load_obj_from_str(obj_src: &str, mtl_src: Option<&str>) -> io::Result<Mesh> {
    let reader = BufReader::new(obj_src.as_bytes());
    parse_obj_stream(reader, None, mtl_src)
}

/// Parses any buffered Wavefront `.obj` stream using either disk `.mtl` lookup or inline `.mtl` text.
fn parse_obj_stream<R: BufRead>(
    reader: R,
    base_dir: Option<&Path>,
    inline_mtl: Option<&str>,
) -> io::Result<Mesh> {
    let mut raw_positions: Vec<Vec3> = Vec::new();
    let mut raw_normals: Vec<Vec3> = Vec::new();
    let mut mtl_entries: HashMap<String, Material> = HashMap::new();
    let mut custom_materials: Vec<MaterialProperties> = Vec::new();

    if let Some(mtl_text) = inline_mtl {
        parse_mtl_stream(
            BufReader::new(mtl_text.as_bytes()),
            &mut mtl_entries,
            &mut custom_materials,
        )?;
    }

    let mut active_material_name = String::new();
    let mut active_material = Material::Whitewash;
    let mut active_part: u8 = 0;
    let mut group_to_part: HashMap<String, u8> = HashMap::new();
    let mut next_part_id: u8 = 0;

    let mut mesh = Mesh::with_capacity(4_096, 8_192);
    let mut vertex_map: HashMap<VertexCacheKey, usize> = HashMap::new();
    let mut has_missing_normals = false;
    let mut face_norm_missing_flags: Vec<bool> = Vec::new();

    for line_res in reader.lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        let mut parts = trimmed.split_whitespace();
        let Some(keyword) = parts.next() else {
            continue;
        };

        match keyword {
            "v" => {
                if let Some(pos) = parse_vec3(&mut parts) {
                    raw_positions.push(pos);
                }
            }
            "vn" => {
                if let Some(n) = parse_vec3(&mut parts) {
                    raw_normals.push(n.normalize());
                }
            }
            "mtllib" => {
                if let Some(dir) = base_dir {
                    let rel = trimmed["mtllib".len()..].trim();
                    if !rel.is_empty() {
                        let mtl_path = dir.join(rel);
                        if mtl_path.exists() {
                            let mtl_file = File::open(mtl_path)?;
                            parse_mtl_stream(
                                BufReader::new(mtl_file),
                                &mut mtl_entries,
                                &mut custom_materials,
                            )?;
                        }
                    }
                }
            }
            "usemtl" => {
                let name = trimmed["usemtl".len()..].trim();
                if name != active_material_name {
                    active_material_name = name.to_string();
                    active_material = resolve_obj_material(name, &mtl_entries);
                }
            }
            "o" | "g" => {
                let group_name = trimmed[keyword.len()..].trim();
                if !group_name.is_empty() {
                    active_part =
                        resolve_group_part(group_name, &mut group_to_part, &mut next_part_id);
                }
            }
            "f" => {
                let corners: Vec<&str> = parts.collect();
                if corners.len() < 3 {
                    continue;
                }

                let mut poly_verts = Vec::with_capacity(corners.len());
                let mut poly_missing_norm = false;

                for token in corners {
                    let Some((v_idx, vn_idx_opt)) =
                        parse_face_corner(token, raw_positions.len(), raw_normals.len())
                    else {
                        poly_verts.clear();
                        break;
                    };

                    if vn_idx_opt.is_none() {
                        poly_missing_norm = true;
                        has_missing_normals = true;
                    }

                    // Key by raw position, normal slot, material slot, and part so smooth vertices stay shared
                    // while hard edges, material boundaries, and animation parts remain cleanly separated.
                    let norm_key = vn_idx_opt.map_or(0, |i| i + 1);
                    let mat_key = material_dedup_key(active_material);
                    let key = (v_idx, norm_key, mat_key, active_part);

                    let vert_idx = if let Some(&existing) = vertex_map.get(&key) {
                        existing
                    } else {
                        let normal =
                            vn_idx_opt.map_or_else(|| Vec3::new(0.0, 0.0, 0.0), |i| raw_normals[i]);
                        let idx = mesh.vertices.len();
                        mesh.vertices.push(Vertex {
                            pos: raw_positions[v_idx],
                            normal,
                            ao: 1.0,
                            material: active_material,
                            part: active_part,
                        });
                        vertex_map.insert(key, idx);
                        idx
                    };
                    poly_verts.push(vert_idx);
                }

                if poly_verts.len() < 3 {
                    continue;
                }

                for i in 1..(poly_verts.len() - 1) {
                    let i0 = poly_verts[0];
                    let i1 = poly_verts[i];
                    let i2 = poly_verts[i + 1];
                    // Preserve explicit OBJ face winding so double-sided surfaces (e.g. pennants) keep both sides.
                    mesh.indices.push([i0, i1, i2]);
                    face_norm_missing_flags.push(poly_missing_norm);
                }
            }
            _ => {}
        }
    }

    mesh.custom_materials = custom_materials;

    if has_missing_normals {
        compute_missing_vertex_normals(&mut mesh, &face_norm_missing_flags);
    }

    normalize_mesh_if_needed(&mut mesh);
    compute_mesh_cavity_ao(&mut mesh);
    Ok(mesh)
}

/// Returns the `.mtl` material name used when exporting a `Material` variant.
fn material_export_name(mat: Material) -> String {
    match mat {
        Material::Custom(idx) => format!("Custom_{idx}"),
        _ => mat.name().to_string(),
    }
}

/// Maps a `Material` variant into a compact deduplication integer key for vertex indexing.
#[inline]
fn material_dedup_key(mat: Material) -> u16 {
    match mat {
        Material::Skin => 0,
        Material::Hair => 1,
        Material::Beard => 2,
        Material::EyeDark => 3,
        Material::Sclera => 19,
        Material::Iris => 20,
        Material::Lips => 4,
        Material::Ruff => 5,
        Material::Doublet => 6,
        Material::Button => 7,
        Material::Whitewash => 8,
        Material::RoofTile => 9,
        Material::Timber => 10,
        Material::SailCloth => 11,
        Material::StoneBase => 12,
        Material::WindowDark => 13,
        Material::CrimsonSeal => 14,
        Material::ArmorSteel => 15,
        Material::GoldBrass => 16,
        Material::DonkeyGrey => 17,
        Material::HorseChestnut => 18,
        Material::Custom(idx) => 64_u16.saturating_add(idx),
    }
}

/// Chooses a single material for an exported triangle via majority vote over its three vertices.
#[inline]
fn triangle_dominant_material(mesh: &Mesh, tri: [usize; 3]) -> Material {
    let m0 = mesh.vertices[tri[0]].material;
    let m1 = mesh.vertices[tri[1]].material;
    let m2 = mesh.vertices[tri[2]].material;
    if m1 == m2 { m1 } else { m0 }
}

/// Chooses a single part ID for an exported triangle via majority vote over its three vertices.
#[inline]
fn triangle_dominant_part(mesh: &Mesh, tri: [usize; 3]) -> u8 {
    let p0 = mesh.vertices[tri[0]].part;
    let p1 = mesh.vertices[tri[1]].part;
    let p2 = mesh.vertices[tri[2]].part;
    if p1 == p2 { p1 } else { p0 }
}

/// Writes the companion Wavefront `.mtl` material library file.
fn write_mtl_file(
    mtl_path: &Path,
    materials: &BTreeMap<String, MaterialProperties>,
) -> io::Result<()> {
    let file = File::create(mtl_path)?;
    let mut out = BufWriter::new(file);
    writeln!(out, "# Wavefront MTL exported by rast3d")?;

    for (name, props) in materials {
        let r = (props.rgb.0 / 255.0).clamp(0.0, 1.0);
        let g = (props.rgb.1 / 255.0).clamp(0.0, 1.0);
        let b = (props.rgb.2 / 255.0).clamp(0.0, 1.0);
        let s = props.specular.clamp(0.0, 1.0);

        writeln!(out)?;
        writeln!(out, "newmtl {name}")?;
        writeln!(out, "Ka {:.6} {:.6} {:.6}", r * 0.14, g * 0.14, b * 0.14)?;
        writeln!(out, "Kd {r:.6} {g:.6} {b:.6}")?;
        writeln!(out, "Ks {s:.6} {s:.6} {s:.6}")?;
        writeln!(out, "Ns 18.0")?;
        writeln!(out, "d 1.0")?;
        writeln!(out, "illum 2")?;
    }

    out.flush()
}

/// Writes vertices, smooth normals, groups, material assignments, and triangle faces to an `.obj` file.
fn write_obj_file(
    obj_path: &Path,
    mtl_filename: &str,
    model_name: &str,
    mesh: &Mesh,
) -> io::Result<()> {
    let file = File::create(obj_path)?;
    let mut out = BufWriter::new(file);

    writeln!(out, "# Wavefront OBJ exported by rast3d")?;
    writeln!(
        out,
        "# Vertices: {}, Triangles: {}",
        mesh.vertices.len(),
        mesh.indices.len()
    )?;
    writeln!(out, "mtllib {mtl_filename}")?;
    writeln!(out, "o {model_name}")?;

    for v in &mesh.vertices {
        writeln!(out, "v {:.6} {:.6} {:.6}", v.pos.x, v.pos.y, v.pos.z)?;
    }
    for v in &mesh.vertices {
        writeln!(
            out,
            "vn {:.6} {:.6} {:.6}",
            v.normal.x, v.normal.y, v.normal.z
        )?;
    }

    // Group faces by (part, material) to avoid repeating `g` / `usemtl` directives per triangle.
    let mut grouped: GroupedFaces = BTreeMap::new();
    for &tri in &mesh.indices {
        let part = triangle_dominant_part(mesh, tri);
        let mat = material_export_name(triangle_dominant_material(mesh, tri));
        grouped.entry((part, mat)).or_default().push(tri);
    }

    let mut current_part: Option<u8> = None;
    for ((part, mat_name), tris) in grouped {
        if current_part != Some(part) {
            writeln!(out, "g part_{part}")?;
            current_part = Some(part);
        }
        writeln!(out, "usemtl {mat_name}")?;
        for [i0, i1, i2] in tris {
            let a = i0 + 1;
            let b = i1 + 1;
            let c = i2 + 1;
            writeln!(out, "f {a}//{a} {b}//{b} {c}//{c}")?;
        }
    }

    out.flush()
}

/// Parses a buffered Wavefront `.mtl` stream and registers matching built-in or custom RGB materials.
fn parse_mtl_stream<R: BufRead>(
    reader: R,
    mtl_entries: &mut HashMap<String, Material>,
    custom_materials: &mut Vec<MaterialProperties>,
) -> io::Result<()> {
    let mut current_name: Option<String> = None;
    let mut kd: Option<(f32, f32, f32)> = None;
    let mut ks: Option<f32> = None;

    let flush_material = |name_opt: Option<String>,
                          kd_opt: Option<(f32, f32, f32)>,
                          ks_opt: Option<f32>,
                          entries: &mut HashMap<String, Material>,
                          custom: &mut Vec<MaterialProperties>| {
        let Some(name) = name_opt else {
            return;
        };

        if let Some(builtin) = Material::from_name(&name) {
            let matches_builtin_kd = match kd_opt {
                None => true,
                Some((r, g, b)) => {
                    let (br, bg, bb) = builtin.base_rgb();
                    ((r * 255.0 - br).abs() <= 6.0)
                        && ((g * 255.0 - bg).abs() <= 6.0)
                        && ((b * 255.0 - bb).abs() <= 6.0)
                }
            };
            if matches_builtin_kd {
                entries.insert(name, builtin);
                return;
            }
        }

        let (r, g, b) = kd_opt.unwrap_or((0.74, 0.74, 0.76));
        let luma = (0.2126 * r + 0.7152 * g + 0.0722 * b).clamp(0.16, 1.0);
        let props = MaterialProperties {
            rgb: (
                (r * 255.0).clamp(0.0, 255.0),
                (g * 255.0).clamp(0.0, 255.0),
                (b * 255.0).clamp(0.0, 255.0),
            ),
            ascii_albedo: luma,
            specular: ks_opt.unwrap_or(0.18).clamp(0.04, 0.75),
        };
        let slot = custom.len().min(u16::MAX as usize) as u16;
        if (slot as usize) == custom.len() {
            custom.push(props);
        }
        entries.insert(name, Material::Custom(slot));
    };

    for line_res in reader.lines() {
        let line = line_res?;
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        let Some(keyword) = parts.next() else {
            continue;
        };
        match keyword {
            "newmtl" => {
                flush_material(
                    current_name.take(),
                    kd.take(),
                    ks.take(),
                    mtl_entries,
                    custom_materials,
                );
                let name = trimmed["newmtl".len()..].trim();
                if !name.is_empty() {
                    current_name = Some(name.to_string());
                }
            }
            "Kd" => {
                if let Some(v) = parse_vec3(&mut parts) {
                    kd = Some((v.x, v.y, v.z));
                }
            }
            "Ks" => {
                if let Some(v) = parse_vec3(&mut parts) {
                    ks = Some((v.x + v.y + v.z) / 3.0);
                }
            }
            _ => {}
        }
    }

    flush_material(current_name, kd, ks, mtl_entries, custom_materials);
    Ok(())
}

/// Resolves an OBJ `usemtl` name against loaded `.mtl` definitions or built-in material names.
fn resolve_obj_material(name: &str, mtl_entries: &HashMap<String, Material>) -> Material {
    if let Some(&mat) = mtl_entries.get(name) {
        return mat;
    }
    Material::from_name(name).unwrap_or(Material::Whitewash)
}

/// Maps an OBJ `o` or `g` identifier to a deterministic `part` index (`0..=255`).
fn resolve_group_part(
    group_name: &str,
    group_to_part: &mut HashMap<String, u8>,
    next_part_id: &mut u8,
) -> u8 {
    if let Some(&existing) = group_to_part.get(group_name) {
        return existing;
    }
    let assigned = if let Some(suffix) = group_name.strip_prefix("part_") {
        suffix.parse::<u8>().unwrap_or_else(|_| {
            let id = *next_part_id;
            *next_part_id = next_part_id.saturating_add(1);
            id
        })
    } else {
        let id = *next_part_id;
        *next_part_id = next_part_id.saturating_add(1);
        id
    };
    group_to_part.insert(group_name.to_string(), assigned);
    assigned
}

/// Parses three whitespace-separated floats into a `Vec3`.
fn parse_vec3<'a>(parts: &mut impl Iterator<Item = &'a str>) -> Option<Vec3> {
    let x = parts.next()?.parse::<f32>().ok()?;
    let y = parts.next()?.parse::<f32>().ok()?;
    let z = parts.next()?.parse::<f32>().ok()?;
    Some(Vec3::new(x, y, z))
}

/// Parses one OBJ face vertex token (`v`, `v/vt`, `v//vn`, or `v/vt/vn`) with 1-based or negative indices.
fn parse_face_corner(
    token: &str,
    pos_count: usize,
    norm_count: usize,
) -> Option<(usize, Option<usize>)> {
    let mut segs = token.split('/');
    let v_raw = segs.next()?.parse::<isize>().ok()?;
    let _vt = segs.next();
    let vn_raw = segs.next().and_then(|s| {
        if s.is_empty() {
            None
        } else {
            s.parse::<isize>().ok()
        }
    });

    let v_idx = resolve_obj_index(v_raw, pos_count)?;
    let vn_idx = match vn_raw {
        Some(raw) => Some(resolve_obj_index(raw, norm_count)?),
        None => None,
    };
    Some((v_idx, vn_idx))
}

/// Converts a 1-based positive or negative relative OBJ index into a 0-based `usize` index.
#[inline]
fn resolve_obj_index(raw: isize, len: usize) -> Option<usize> {
    match raw.cmp(&0) {
        Ordering::Greater => {
            let idx = (raw - 1) as usize;
            if idx < len { Some(idx) } else { None }
        }
        Ordering::Less => {
            let offset = (-raw) as usize;
            len.checked_sub(offset)
        }
        Ordering::Equal => None,
    }
}

/// Computes smooth area-weighted vertex normals for faces that omitted `vn` attributes.
fn compute_missing_vertex_normals(mesh: &mut Mesh, missing_flags: &[bool]) {
    let mut accum = vec![Vec3::default(); mesh.vertices.len()];
    let mut needs_fix = vec![false; mesh.vertices.len()];

    for (&[i0, i1, i2], &missing) in mesh.indices.iter().zip(missing_flags.iter()) {
        if !missing {
            continue;
        }
        let p0 = mesh.vertices[i0].pos;
        let p1 = mesh.vertices[i1].pos;
        let p2 = mesh.vertices[i2].pos;
        let face_n = p1.sub(p0).cross(p2.sub(p0));
        accum[i0] = accum[i0].add(face_n);
        accum[i1] = accum[i1].add(face_n);
        accum[i2] = accum[i2].add(face_n);
        needs_fix[i0] = true;
        needs_fix[i1] = true;
        needs_fix[i2] = true;
    }

    for (idx, flag) in needs_fix.iter().enumerate() {
        if *flag {
            mesh.vertices[idx].normal = accum[idx].normalize();
        }
    }
}

/// Centers and scales arbitrary external meshes to fit the fixed camera framing when outside canonical bounds.
fn normalize_mesh_if_needed(mesh: &mut Mesh) {
    let Some((min_p, max_p)) = mesh.bounding_box() else {
        return;
    };
    let center = min_p.add(max_p).scale(0.5);
    let extents = max_p.sub(min_p);
    let max_half = extents.x.max(extents.y).max(extents.z) * 0.5;
    if max_half < 1e-5 {
        return;
    }

    // Preserve exact world coordinates when an OBJ already matches the renderer's canonical volume
    // so migrated models keep their original animation pivots and framing scales.
    if (0.45..=2.20).contains(&max_half) && center.length() <= 0.45 {
        return;
    }

    let target_half = 1.08_f32;
    let inv_scale = target_half / max_half;
    for v in &mut mesh.vertices {
        v.pos = v.pos.sub(center).scale(inv_scale);
    }
}

/// Estimates per-vertex local cavity ambient occlusion from edge inclination and normal convergence.
fn compute_mesh_cavity_ao(mesh: &mut Mesh) {
    let n = mesh.vertices.len();
    if n == 0 {
        return;
    }

    let mut concavity = vec![0.0_f32; n];
    let mut weight = vec![0.0_f32; n];

    let mut accumulate_edge = |u: usize, v: usize| {
        let delta = mesh.vertices[v].pos.sub(mesh.vertices[u].pos);
        let len = delta.length();
        if len > 1e-6 {
            let dir = delta.scale(1.0 / len);
            let pos_inclin = dir.dot(mesh.vertices[u].normal);
            // Normals converging toward each other across an edge indicate a concave valley or fold.
            let norm_converge = mesh.vertices[u]
                .normal
                .sub(mesh.vertices[v].normal)
                .dot(dir);
            let score = pos_inclin.max(0.0) * 1.4 + norm_converge.max(0.0) * 0.9;
            concavity[u] += score;
            weight[u] += 1.0;
        }
    };

    for &[a, b, c] in &mesh.indices {
        accumulate_edge(a, b);
        accumulate_edge(b, a);
        accumulate_edge(b, c);
        accumulate_edge(c, b);
        accumulate_edge(c, a);
        accumulate_edge(a, c);
    }

    let mut raw_cav = vec![0.0_f32; n];
    for i in 0..n {
        if weight[i] > 0.0 {
            raw_cav[i] = concavity[i] / weight[i];
        }
    }

    // Diffuse cavity estimates across 3 neighbor passes so dense meshes capture broader creases.
    let mut diffused = raw_cav.clone();
    for _ in 0..3 {
        let mut next_sum = vec![0.0_f32; n];
        let mut next_cnt = vec![0.0_f32; n];
        for &[a, b, c] in &mesh.indices {
            for (u, v) in [(a, b), (b, a), (b, c), (c, b), (c, a), (a, c)] {
                next_sum[u] += diffused[v];
                next_cnt[u] += 1.0;
            }
        }
        for i in 0..n {
            if next_cnt[i] > 0.0 {
                let neighbor_avg = next_sum[i] / next_cnt[i];
                diffused[i] = (raw_cav[i] * 0.45 + neighbor_avg * 0.55).max(raw_cav[i] * 0.75);
            }
        }
    }

    for (vertex, &cavity) in mesh.vertices.iter_mut().zip(diffused.iter()) {
        vertex.ao = (1.0 - cavity * 1.65).clamp(0.28, 1.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Creates a unique temporary directory for OBJ/MTL integration tests.
    fn temp_dir(label: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("rast3d_obj_test_{label}_{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Verifies that exporting and reloading an OBJ/MTL pair preserves geometry, groups, and materials.
    #[test]
    fn roundtrip_obj_and_mtl_preserves_geometry_groups_and_materials() {
        let dir = temp_dir("roundtrip");
        let obj_path = dir.join("sample.obj");

        let mut mesh = Mesh::with_capacity(6, 2);
        mesh.vertices.push(Vertex {
            pos: Vec3::new(-0.8, -0.8, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 1.0,
            material: Material::Skin,
            part: 0,
        });
        mesh.vertices.push(Vertex {
            pos: Vec3::new(0.8, -0.8, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 1.0,
            material: Material::Skin,
            part: 0,
        });
        mesh.vertices.push(Vertex {
            pos: Vec3::new(0.0, 0.8, 0.0),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 1.0,
            material: Material::Skin,
            part: 0,
        });
        mesh.vertices.push(Vertex {
            pos: Vec3::new(-0.5, -0.5, 0.5),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 1.0,
            material: Material::Ruff,
            part: 2,
        });
        mesh.vertices.push(Vertex {
            pos: Vec3::new(0.5, -0.5, 0.5),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 1.0,
            material: Material::Ruff,
            part: 2,
        });
        mesh.vertices.push(Vertex {
            pos: Vec3::new(0.0, 0.5, 0.5),
            normal: Vec3::new(0.0, 0.0, 1.0),
            ao: 1.0,
            material: Material::Ruff,
            part: 2,
        });
        mesh.indices.push([0, 1, 2]);
        mesh.indices.push([3, 4, 5]);

        export_mesh_to_obj("sample", &mesh, &obj_path).unwrap();
        let loaded = load_obj_mesh(&obj_path).unwrap();

        assert_eq!(loaded.vertices.len(), 6);
        assert_eq!(loaded.indices.len(), 2);
        assert!(
            loaded
                .vertices
                .iter()
                .any(|v| v.material == Material::Skin && v.part == 0)
        );
        assert!(
            loaded
                .vertices
                .iter()
                .any(|v| v.material == Material::Ruff && v.part == 2)
        );

        let _ = fs::remove_dir_all(&dir);
    }

    /// Verifies custom `.mtl` RGB loading, quad fan triangulation, bounds normalization, and generated normals.
    #[test]
    fn loads_external_obj_with_custom_mtl_quad_and_missing_normals() {
        let dir = temp_dir("external");
        let obj_path = dir.join("quad.obj");
        let mtl_path = dir.join("quad.mtl");

        fs::write(
            &mtl_path,
            "newmtl BrightCoral\nKd 0.90 0.25 0.20\nKs 0.40 0.40 0.40\n",
        )
        .unwrap();
        fs::write(
            &obj_path,
            "mtllib quad.mtl\no Blade\nusemtl BrightCoral\nv -10 -10 0\nv 10 -10 0\nv 10 10 0\nv -10 10 0\nf 1 2 3 4\n",
        )
        .unwrap();

        let loaded = load_obj_mesh(&obj_path).unwrap();
        assert_eq!(loaded.vertices.len(), 4);
        assert_eq!(loaded.indices.len(), 2);
        assert_eq!(loaded.custom_materials.len(), 1);
        assert!((loaded.custom_materials[0].rgb.0 - 229.5).abs() < 0.5);
        assert!((loaded.vertices[0].normal.z - 1.0).abs() < 1e-4);

        let (min_p, max_p) = loaded.bounding_box().unwrap();
        assert!(max_p.x <= 1.15 && min_p.x >= -1.15);

        let _ = fs::remove_dir_all(&dir);
    }
}
