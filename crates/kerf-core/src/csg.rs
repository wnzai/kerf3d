use crate::math::{Plane, Vec3};
use crate::mesh::Mesh;

const PLANE_EPS: f64 = 1e-6;

#[derive(Debug, Clone)]
struct Polygon {
    vertices: Vec<Vec3>,
    plane: Plane,
}

impl Polygon {
    fn from_vertices(vertices: Vec<Vec3>) -> Option<Self> {
        if vertices.len() < 3 {
            return None;
        }
        // Find non-collinear triple for robust plane calculation
        let a = vertices[0];
        for i in 1..(vertices.len() - 1) {
            if let Some(plane) = Plane::from_points(a, vertices[i], vertices[i + 1]) {
                return Some(Self { vertices, plane });
            }
        }
        None
    }

    fn flip(&mut self) {
        self.vertices.reverse();
        self.plane.flip();
    }
}

const COPLANAR: u8 = 0;
const FRONT: u8 = 1;
const BACK: u8 = 2;
const SPANNING: u8 = 3;

fn split_polygon(
    plane: &Plane,
    polygon: &Polygon,
    mut coplanar: Option<&mut Vec<Polygon>>,
    front: &mut Vec<Polygon>,
    back: &mut Vec<Polygon>,
) {
    let mut poly_type = 0u8;
    let mut types = Vec::with_capacity(polygon.vertices.len());
    for &v in &polygon.vertices {
        let d = plane.signed_distance(v);
        let t = if d < -PLANE_EPS {
            BACK
        } else if d > PLANE_EPS {
            FRONT
        } else {
            COPLANAR
        };
        poly_type |= t;
        types.push(t);
    }

    match poly_type {
        COPLANAR => {
            if let Some(ref mut cop) = coplanar {
                cop.push(polygon.clone());
            } else if plane.normal.dot(polygon.plane.normal) > 0.0 {
                front.push(polygon.clone());
            } else {
                back.push(polygon.clone());
            }
        }
        FRONT => front.push(polygon.clone()),
        BACK => back.push(polygon.clone()),
        SPANNING => {
            let mut f = Vec::with_capacity(polygon.vertices.len() + 1);
            let mut b = Vec::with_capacity(polygon.vertices.len() + 1);
            let n = polygon.vertices.len();
            for i in 0..n {
                let j = (i + 1) % n;
                let ti = types[i];
                let tj = types[j];
                let vi = polygon.vertices[i];
                let vj = polygon.vertices[j];
                if ti != BACK {
                    f.push(vi);
                }
                if ti != FRONT {
                    b.push(vi);
                }
                if (ti | tj) == SPANNING {
                    let denom = plane.normal.dot(vj - vi);
                    let t = if denom.abs() > 1e-14 {
                        ((plane.w - plane.normal.dot(vi)) / denom).clamp(0.0, 1.0)
                    } else {
                        0.5
                    };
                    let v = vi.lerp(vj, t);
                    f.push(v);
                    b.push(v);
                }
            }
            if let Some(pf) = Polygon::from_vertices(dedup_poly_verts(f)) {
                front.push(pf);
            }
            if let Some(pb) = Polygon::from_vertices(dedup_poly_verts(b)) {
                back.push(pb);
            }
        }
        _ => {}
    }
}

fn dedup_poly_verts(verts: Vec<Vec3>) -> Vec<Vec3> {
    let mut out: Vec<Vec3> = Vec::with_capacity(verts.len());
    for v in verts {
        if let Some(&last) = out.last() {
            if last.dist_sq(v) < 1e-12 {
                continue;
            }
        }
        out.push(v);
    }
    while out.len() > 1 && out.first().unwrap().dist_sq(*out.last().unwrap()) < 1e-12 {
        out.pop();
    }
    out
}

#[derive(Debug, Clone)]
struct BspNode {
    plane: Plane,
    front: Option<Box<BspNode>>,
    back: Option<Box<BspNode>>,
    polygons: Vec<Polygon>,
}

impl BspNode {
    fn from_polygons(polygons: Vec<Polygon>) -> Option<Self> {
        if polygons.is_empty() {
            return None;
        }
        let mut node = Self {
            plane: polygons[polygons.len() / 2].plane,
            front: None,
            back: None,
            polygons: Vec::new(),
        };
        node.build(polygons, 0);
        Some(node)
    }

    fn build(&mut self, polygons: Vec<Polygon>, depth: usize) {
        if polygons.is_empty() {
            return;
        }
        // Cap recursion depth for pathological inputs while keeping normal meshes exact
        if depth > 96 {
            self.polygons.extend(polygons);
            return;
        }

        let mut front = Vec::new();
        let mut back = Vec::new();
        for poly in polygons {
            split_polygon(
                &self.plane,
                &poly,
                Some(&mut self.polygons),
                &mut front,
                &mut back,
            );
        }

        if !front.is_empty() {
            if self.front.is_none() {
                let pivot = front[front.len() / 2].plane;
                self.front = Some(Box::new(BspNode {
                    plane: pivot,
                    front: None,
                    back: None,
                    polygons: Vec::new(),
                }));
            }
            if let Some(ref mut f) = self.front {
                f.build(front, depth + 1);
            }
        }

        if !back.is_empty() {
            if self.back.is_none() {
                let pivot = back[back.len() / 2].plane;
                self.back = Some(Box::new(BspNode {
                    plane: pivot,
                    front: None,
                    back: None,
                    polygons: Vec::new(),
                }));
            }
            if let Some(ref mut b) = self.back {
                b.build(back, depth + 1);
            }
        }
    }

    fn invert(&mut self) {
        for p in &mut self.polygons {
            p.flip();
        }
        self.plane.flip();
        if let Some(ref mut f) = self.front {
            f.invert();
        }
        if let Some(ref mut b) = self.back {
            b.invert();
        }
        std::mem::swap(&mut self.front, &mut self.back);
    }

    fn clip_polygons(&self, polygons: Vec<Polygon>) -> Vec<Polygon> {
        let mut front = Vec::new();
        let mut back = Vec::new();
        for poly in polygons {
            split_polygon(&self.plane, &poly, None, &mut front, &mut back);
        }
        let mut result = if let Some(ref f) = self.front {
            f.clip_polygons(front)
        } else {
            front
        };
        if let Some(ref b) = self.back {
            result.extend(b.clip_polygons(back));
        }
        result
    }

    fn clip_to(&mut self, other: &BspNode) {
        let polys = std::mem::take(&mut self.polygons);
        self.polygons = other.clip_polygons(polys);
        if let Some(ref mut f) = self.front {
            f.clip_to(other);
        }
        if let Some(ref mut b) = self.back {
            b.clip_to(other);
        }
    }

    fn collect_polygons(&self, out: &mut Vec<Polygon>) {
        out.extend(self.polygons.iter().cloned());
        if let Some(ref f) = self.front {
            f.collect_polygons(out);
        }
        if let Some(ref b) = self.back {
            b.collect_polygons(out);
        }
    }
}

fn mesh_to_polygons(mesh: &Mesh) -> Vec<Polygon> {
    let mut polys = Vec::with_capacity(mesh.triangles.len());
    for &[a, b, c] in &mesh.triangles {
        let va = mesh.vertices[a as usize];
        let vb = mesh.vertices[b as usize];
        let vc = mesh.vertices[c as usize];
        if let Some(p) = Polygon::from_vertices(vec![va, vb, vc]) {
            polys.push(p);
        }
    }
    polys
}

fn polygons_to_mesh(polys: &[Polygon]) -> Mesh {
    let mut mesh = Mesh::new();
    for poly in polys {
        if poly.vertices.len() < 3 {
            continue;
        }
        let base = mesh.vertices.len() as u32;
        for &v in &poly.vertices {
            mesh.push_vertex(v);
        }
        for i in 2..poly.vertices.len() {
            mesh.push_triangle(base, base + (i as u32 - 1), base + (i as u32));
        }
    }
    finalize_csg_mesh(mesh)
}

fn finalize_csg_mesh(mut mesh: Mesh) -> Mesh {
    mesh.weld_vertices(1e-5);
    mesh.remove_duplicate_and_cancelling_faces();
    mesh.heal_t_junctions(1e-4);
    mesh.weld_vertices(1e-5);
    mesh.remove_duplicate_and_cancelling_faces();
    mesh.compact_vertices();
    mesh.ensure_outward_normals();
    mesh
}

/// Pure-Rust CSG Union (`A ∪ B`).
pub fn csg_union(a: &Mesh, b: &Mesh) -> Mesh {
    if a.triangles.is_empty() {
        return b.clone();
    }
    if b.triangles.is_empty() {
        return a.clone();
    }
    if !a.aabb().intersects(&b.aabb(), 1e-5) {
        let mut out = a.clone();
        out.append(b);
        return out;
    }

    let Some(mut node_a) = BspNode::from_polygons(mesh_to_polygons(a)) else {
        return b.clone();
    };
    let Some(mut node_b) = BspNode::from_polygons(mesh_to_polygons(b)) else {
        return a.clone();
    };

    node_a.clip_to(&node_b);
    node_b.clip_to(&node_a);
    node_b.invert();
    node_b.clip_to(&node_a);
    node_b.invert();

    let mut b_polys = Vec::new();
    node_b.collect_polygons(&mut b_polys);
    node_a.build(b_polys, 0);

    let mut result_polys = Vec::new();
    node_a.collect_polygons(&mut result_polys);
    polygons_to_mesh(&result_polys)
}

/// Pure-Rust CSG Difference (`A \ B`).
pub fn csg_difference(a: &Mesh, b: &Mesh) -> Mesh {
    if a.triangles.is_empty() || b.triangles.is_empty() {
        return a.clone();
    }
    if !a.aabb().intersects(&b.aabb(), 1e-5) {
        return a.clone();
    }

    let Some(mut node_a) = BspNode::from_polygons(mesh_to_polygons(a)) else {
        return Mesh::new();
    };
    let Some(mut node_b) = BspNode::from_polygons(mesh_to_polygons(b)) else {
        return a.clone();
    };

    node_a.invert();
    node_a.clip_to(&node_b);
    node_b.clip_to(&node_a);
    node_b.invert();
    node_b.clip_to(&node_a);
    node_b.invert();

    let mut b_polys = Vec::new();
    node_b.collect_polygons(&mut b_polys);
    node_a.build(b_polys, 0);
    node_a.invert();

    let mut result_polys = Vec::new();
    node_a.collect_polygons(&mut result_polys);
    polygons_to_mesh(&result_polys)
}

/// Pure-Rust CSG Intersection (`A ∩ B`).
pub fn csg_intersection(a: &Mesh, b: &Mesh) -> Mesh {
    if a.triangles.is_empty() || b.triangles.is_empty() {
        return Mesh::new();
    }
    if !a.aabb().intersects(&b.aabb(), 1e-5) {
        return Mesh::new();
    }

    let Some(mut node_a) = BspNode::from_polygons(mesh_to_polygons(a)) else {
        return Mesh::new();
    };
    let Some(mut node_b) = BspNode::from_polygons(mesh_to_polygons(b)) else {
        return Mesh::new();
    };

    node_a.invert();
    node_b.clip_to(&node_a);
    node_b.invert();
    node_a.clip_to(&node_b);
    node_b.clip_to(&node_a);

    let mut b_polys = Vec::new();
    node_b.collect_polygons(&mut b_polys);
    node_a.build(b_polys, 0);
    node_a.invert();

    let mut result_polys = Vec::new();
    node_a.collect_polygons(&mut result_polys);
    polygons_to_mesh(&result_polys)
}
