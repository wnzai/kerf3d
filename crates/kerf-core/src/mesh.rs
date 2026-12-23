use crate::math::{Aabb, Mat4, Vec3};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PartMotion {
    Hinge {
        pivot: [f64; 3],
        axis: [f64; 3],
        min_deg: f64,
        max_deg: f64,
    },
    Spin {
        pivot: [f64; 3],
        axis: [f64; 3],
        gear_ratio: f64,
    },
    Slide {
        axis: [f64; 3],
        travel_mm: f64,
    },
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TopologyStats {
    pub unique_edges: usize,
    pub boundary_edges: usize,
    pub non_manifold_edges: usize,
    pub euler_characteristic: i64,
    pub is_watertight: bool,
    pub is_manifold: bool,
}

#[derive(Debug, Clone, Default)]
pub struct Mesh {
    pub vertices: Vec<Vec3>,
    pub triangles: Vec<[u32; 3]>,
}

impl Mesh {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_capacity(verts: usize, tris: usize) -> Self {
        Self {
            vertices: Vec::with_capacity(verts),
            triangles: Vec::with_capacity(tris),
        }
    }

    pub fn push_vertex(&mut self, v: Vec3) -> u32 {
        let idx = self.vertices.len() as u32;
        self.vertices.push(v);
        idx
    }

    pub fn push_triangle(&mut self, a: u32, b: u32, c: u32) {
        if a != b && b != c && c != a {
            self.triangles.push([a, b, c]);
        }
    }

    pub fn append(&mut self, other: &Mesh) {
        let offset = self.vertices.len() as u32;
        self.vertices.extend_from_slice(&other.vertices);
        self.triangles.extend(
            other
                .triangles
                .iter()
                .map(|&[a, b, c]| [a + offset, b + offset, c + offset]),
        );
    }

    pub fn transform(&self, mat: &Mat4) -> Self {
        let flip = mat.determinant3() < 0.0;
        let vertices = self
            .vertices
            .iter()
            .map(|&v| mat.transform_point(v))
            .collect();
        let triangles = if flip {
            self.triangles.iter().map(|&[a, b, c]| [a, c, b]).collect()
        } else {
            self.triangles.clone()
        };
        Self {
            vertices,
            triangles,
        }
    }

    pub fn translate(&self, dx: f64, dy: f64, dz: f64) -> Self {
        self.transform(&Mat4::translation(dx, dy, dz))
    }

    pub fn aabb(&self) -> Aabb {
        let mut box3 = Aabb::empty();
        for &v in &self.vertices {
            box3.expand_point(v);
        }
        box3
    }

    pub fn triangle_normal(&self, tri: [u32; 3]) -> Vec3 {
        let a = self.vertices[tri[0] as usize];
        let b = self.vertices[tri[1] as usize];
        let c = self.vertices[tri[2] as usize];
        (b - a).cross(c - a).normalize_or_zero()
    }

    pub fn triangle_area(&self, tri: [u32; 3]) -> f64 {
        let a = self.vertices[tri[0] as usize];
        let b = self.vertices[tri[1] as usize];
        let c = self.vertices[tri[2] as usize];
        0.5 * (b - a).cross(c - a).length()
    }

    pub fn signed_volume(&self) -> f64 {
        let mut sum = 0.0;
        for &[i0, i1, i2] in &self.triangles {
            let v0 = self.vertices[i0 as usize];
            let v1 = self.vertices[i1 as usize];
            let v2 = self.vertices[i2 as usize];
            sum += v0.dot(v1.cross(v2));
        }
        sum / 6.0
    }

    pub fn volume(&self) -> f64 {
        self.signed_volume().abs()
    }

    pub fn surface_area(&self) -> f64 {
        self.triangles
            .iter()
            .map(|&tri| self.triangle_area(tri))
            .sum()
    }

    pub fn center_of_mass(&self) -> Vec3 {
        let mut vol6 = 0.0;
        let mut weighted = Vec3::ZERO;
        for &[i0, i1, i2] in &self.triangles {
            let v0 = self.vertices[i0 as usize];
            let v1 = self.vertices[i1 as usize];
            let v2 = self.vertices[i2 as usize];
            let dv6 = v0.dot(v1.cross(v2));
            vol6 += dv6;
            weighted = weighted + (v0 + v1 + v2) * (dv6 * 0.25);
        }
        if vol6.abs() > 1e-12 {
            weighted / vol6
        } else {
            self.aabb().center()
        }
    }

    pub fn flip_winding(&mut self) {
        for tri in &mut self.triangles {
            tri.swap(1, 2);
        }
    }

    pub fn ensure_outward_normals(&mut self) {
        if self.signed_volume() < 0.0 {
            self.flip_winding();
        }
    }

    /// Spatial-hash vertex welding with 27-neighbor search (immune to cell boundaries).
    pub fn weld_vertices(&mut self, eps: f64) {
        if self.vertices.is_empty() {
            return;
        }
        let inv = 1.0 / eps.max(1e-9);
        let eps_sq = eps * eps;
        let mut grid: HashMap<(i64, i64, i64), Vec<u32>> = HashMap::new();
        let mut new_verts: Vec<Vec3> = Vec::with_capacity(self.vertices.len());
        let mut remap: Vec<u32> = Vec::with_capacity(self.vertices.len());

        for &v in &self.vertices {
            let gx = (v.x * inv).floor() as i64;
            let gy = (v.y * inv).floor() as i64;
            let gz = (v.z * inv).floor() as i64;

            let mut found = None;
            'search: for dx in -1..=1 {
                for dy in -1..=1 {
                    for dz in -1..=1 {
                        if let Some(bucket) = grid.get(&(gx + dx, gy + dy, gz + dz)) {
                            for &cand in bucket {
                                if new_verts[cand as usize].dist_sq(v) <= eps_sq {
                                    found = Some(cand);
                                    break 'search;
                                }
                            }
                        }
                    }
                }
            }

            let idx = match found {
                Some(i) => i,
                None => {
                    let i = new_verts.len() as u32;
                    new_verts.push(v);
                    grid.entry((gx, gy, gz)).or_default().push(i);
                    i
                }
            };
            remap.push(idx);
        }

        self.vertices = new_verts;
        for tri in &mut self.triangles {
            tri[0] = remap[tri[0] as usize];
            tri[1] = remap[tri[1] as usize];
            tri[2] = remap[tri[2] as usize];
        }
        self.prune_degenerate(1e-11);
    }

    pub fn prune_degenerate(&mut self, area_eps: f64) {
        let verts = &self.vertices;
        self.triangles.retain(|&[a, b, c]| {
            if a == b || b == c || c == a {
                return false;
            }
            let va = verts[a as usize];
            let vb = verts[b as usize];
            let vc = verts[c as usize];
            0.5 * (vb - va).cross(vc - va).length() > area_eps
        });
    }

    /// Removes exact duplicate faces and cancelling opposite-winding coincident faces (deterministic).
    pub fn remove_duplicate_and_cancelling_faces(&mut self) {
        let mut counts: BTreeMap<[u32; 3], i32> = BTreeMap::new();
        for &[a, b, c] in &self.triangles {
            // Canonical cyclic rotation + orientation sign
            let (canon, sign) = canonical_tri(a, b, c);
            *counts.entry(canon).or_insert(0) += sign;
        }
        let mut out = Vec::with_capacity(self.triangles.len());
        for (tri, count) in counts {
            if count > 0 {
                out.push(tri);
            } else if count < 0 {
                out.push([tri[0], tri[2], tri[1]]);
            }
        }
        self.triangles = out;
    }

    /// Compacts vertex buffer to remove unreferenced vertices.
    pub fn compact_vertices(&mut self) {
        let mut map: Vec<Option<u32>> = vec![None; self.vertices.len()];
        let mut new_verts = Vec::with_capacity(self.vertices.len());
        for tri in &mut self.triangles {
            for idx in tri.iter_mut() {
                let old = *idx as usize;
                let new_idx = match map[old] {
                    Some(i) => i,
                    None => {
                        let i = new_verts.len() as u32;
                        new_verts.push(self.vertices[old]);
                        map[old] = Some(i);
                        i
                    }
                };
                *idx = new_idx;
            }
        }
        self.vertices = new_verts;
    }

    /// Splits edges that have T-junction vertices lying on their interior.
    pub fn heal_t_junctions(&mut self, eps: f64) {
        let eps_sq = eps * eps;
        for _pass in 0..8 {
            // Find boundary edges (half-edges without reverse partner)
            let mut half_edges: HashMap<(u32, u32), u32> = HashMap::new();
            for &[a, b, c] in &self.triangles {
                for &(u, v) in &[(a, b), (b, c), (c, a)] {
                    *half_edges.entry((u, v)).or_insert(0) += 1;
                }
            }
            let mut boundary_verts: BTreeSet<u32> = BTreeSet::new();
            for (&(u, v), &cnt) in &half_edges {
                let rev = half_edges.get(&(v, u)).copied().unwrap_or(0);
                if cnt != rev {
                    boundary_verts.insert(u);
                    boundary_verts.insert(v);
                }
            }
            if boundary_verts.is_empty() {
                break;
            }

            let cand_verts: Vec<u32> = boundary_verts.into_iter().collect();
            let mut split_any = false;
            let mut new_tris = Vec::with_capacity(self.triangles.len() + 32);

            for &[a, b, c] in &self.triangles {
                let mut split_tri = None;
                let edges = [(a, b, c), (b, c, a), (c, a, b)];
                'edge_loop: for &(u, v, opp) in &edges {
                    let pu = self.vertices[u as usize];
                    let pv = self.vertices[v as usize];
                    let uv = pv - pu;
                    let len_sq = uv.length_sq();
                    if len_sq < 1e-12 {
                        continue;
                    }
                    let min_p = pu.min(pv) - Vec3::new(eps, eps, eps);
                    let max_p = pu.max(pv) + Vec3::new(eps, eps, eps);

                    let mut best_t = None;
                    let mut best_w = 0u32;
                    let mut best_d2 = eps_sq;

                    for &w in &cand_verts {
                        if w == u || w == v || w == opp {
                            continue;
                        }
                        let pw = self.vertices[w as usize];
                        if pw.x < min_p.x
                            || pw.x > max_p.x
                            || pw.y < min_p.y
                            || pw.y > max_p.y
                            || pw.z < min_p.z
                            || pw.z > max_p.z
                        {
                            continue;
                        }
                        let t = (pw - pu).dot(uv) / len_sq;
                        if t > 1e-4 && t < 1.0 - 1e-4 {
                            let proj = pu + uv * t;
                            let d2 = pw.dist_sq(proj);
                            if d2 < best_d2 {
                                best_d2 = d2;
                                best_t = Some(t);
                                best_w = w;
                            }
                        }
                    }

                    if best_t.is_some() {
                        split_tri = Some(([u, best_w, opp], [best_w, v, opp]));
                        break 'edge_loop;
                    }
                }

                if let Some((t1, t2)) = split_tri {
                    new_tris.push(t1);
                    new_tris.push(t2);
                    split_any = true;
                } else {
                    new_tris.push([a, b, c]);
                }
            }

            self.triangles = new_tris;
            if !split_any {
                break;
            }
        }
        self.prune_degenerate(1e-11);
    }

    pub fn topology_stats(&self) -> TopologyStats {
        if self.triangles.is_empty() {
            return TopologyStats::default();
        }
        let mut directed: HashMap<(u32, u32), u32> = HashMap::new();
        let mut undirected: HashMap<(u32, u32), u32> = HashMap::new();
        let mut used_verts: HashSet<u32> = HashSet::new();

        for &[a, b, c] in &self.triangles {
            used_verts.insert(a);
            used_verts.insert(b);
            used_verts.insert(c);
            for &(u, v) in &[(a, b), (b, c), (c, a)] {
                *directed.entry((u, v)).or_insert(0) += 1;
                let key = if u < v { (u, v) } else { (v, u) };
                *undirected.entry(key).or_insert(0) += 1;
            }
        }

        let mut boundary_edges = 0usize;
        let mut non_manifold_edges = 0usize;

        for (&(u, v), &total) in &undirected {
            let fwd = directed.get(&(u, v)).copied().unwrap_or(0);
            let rev = directed.get(&(v, u)).copied().unwrap_or(0);
            if total == 1 {
                boundary_edges += 1;
            } else if total == 2 {
                if fwd != 1 || rev != 1 {
                    non_manifold_edges += 1;
                }
            } else {
                non_manifold_edges += 1;
            }
        }

        let v_cnt = used_verts.len() as i64;
        let e_cnt = undirected.len() as i64;
        let f_cnt = self.triangles.len() as i64;
        let euler = v_cnt - e_cnt + f_cnt;

        TopologyStats {
            unique_edges: undirected.len(),
            boundary_edges,
            non_manifold_edges,
            euler_characteristic: euler,
            is_watertight: boundary_edges == 0 && non_manifold_edges == 0 && !self.triangles.is_empty(),
            is_manifold: non_manifold_edges == 0 && !self.triangles.is_empty(),
        }
    }

    /// Generates flat render buffers with per-face flat/crease normals suitable for WebGL/Three.js.
    pub fn to_render_buffers(&self, crease_angle_deg: f64) -> (Vec<f32>, Vec<f32>, Vec<u32>) {
        let cos_thresh = crease_angle_deg.to_radians().cos();
        let face_normals: Vec<Vec3> = self
            .triangles
            .iter()
            .map(|&tri| self.triangle_normal(tri))
            .collect();

        // Build vertex -> incident faces map
        let mut vert_faces: Vec<Vec<usize>> = vec![Vec::new(); self.vertices.len()];
        for (fi, &[a, b, c]) in self.triangles.iter().enumerate() {
            vert_faces[a as usize].push(fi);
            vert_faces[b as usize].push(fi);
            vert_faces[c as usize].push(fi);
        }

        let mut positions = Vec::with_capacity(self.triangles.len() * 9);
        let mut normals = Vec::with_capacity(self.triangles.len() * 9);
        let mut indices = Vec::with_capacity(self.triangles.len() * 3);

        for (fi, &tri) in self.triangles.iter().enumerate() {
            let fn0 = face_normals[fi];
            for &vi in &tri {
                let mut acc = Vec3::ZERO;
                for &other_fi in &vert_faces[vi as usize] {
                    let fn1 = face_normals[other_fi];
                    if fn0.dot(fn1) >= cos_thresh {
                        acc = acc + fn1;
                    }
                }
                let n = acc.normalize().unwrap_or(fn0);
                let p = self.vertices[vi as usize];
                let out_idx = (positions.len() / 3) as u32;
                positions.push(p.x as f32);
                positions.push(p.y as f32);
                positions.push(p.z as f32);
                normals.push(n.x as f32);
                normals.push(n.y as f32);
                normals.push(n.z as f32);
                indices.push(out_idx);
            }
        }

        (positions, normals, indices)
    }
}

fn canonical_tri(a: u32, b: u32, c: u32) -> ([u32; 3], i32) {
    let mut sorted = [a, b, c];
    let mut swaps = 0;
    if sorted[0] > sorted[1] {
        sorted.swap(0, 1);
        swaps += 1;
    }
    if sorted[1] > sorted[2] {
        sorted.swap(1, 2);
        swaps += 1;
    }
    if sorted[0] > sorted[1] {
        sorted.swap(0, 1);
        swaps += 1;
    }
    let sign = if swaps % 2 == 0 { 1 } else { -1 };
    (sorted, sign)
}

#[derive(Debug, Clone)]
pub struct ScenePart {
    pub id: String,
    pub name: String,
    pub color: String,
    pub material: String,
    pub motion: Option<PartMotion>,
    pub mesh: Mesh,
}

#[derive(Debug, Clone)]
pub struct Scene {
    pub name: String,
    pub title: String,
    pub description: String,
    pub units: String,
    pub parts: Vec<ScenePart>,
}

impl Scene {
    pub fn combined_mesh(&self) -> Mesh {
        let total_v: usize = self.parts.iter().map(|p| p.mesh.vertices.len()).sum();
        let total_t: usize = self.parts.iter().map(|p| p.mesh.triangles.len()).sum();
        let mut out = Mesh::with_capacity(total_v, total_t);
        for part in &self.parts {
            out.append(&part.mesh);
        }
        out
    }

    pub fn aabb(&self) -> Aabb {
        let mut box3 = Aabb::empty();
        for part in &self.parts {
            box3 = box3.union(&part.mesh.aabb());
        }
        box3
    }
}
