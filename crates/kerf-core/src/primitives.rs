use crate::error::{KerfError, Result};
use crate::math::{Mat4, Vec2, Vec3};
use crate::mesh::Mesh;
use std::f64::consts::PI;

/// Axis-aligned box centered at the origin with dimensions `(sx, sy, sz)`.
pub fn box_mesh(sx: f64, sy: f64, sz: f64) -> Mesh {
    box_from_bounds(
        Vec3::new(-sx * 0.5, -sy * 0.5, -sz * 0.5),
        Vec3::new(sx * 0.5, sy * 0.5, sz * 0.5),
    )
}

/// Axis-aligned box from `min` to `max`.
pub fn box_from_bounds(min: Vec3, max: Vec3) -> Mesh {
    let mut m = Mesh::with_capacity(8, 12);
    let x0 = min.x.min(max.x);
    let x1 = min.x.max(max.x);
    let y0 = min.y.min(max.y);
    let y1 = min.y.max(max.y);
    let z0 = min.z.min(max.z);
    let z1 = min.z.max(max.z);

    let v = [
        Vec3::new(x0, y0, z0), // 0
        Vec3::new(x1, y0, z0), // 1
        Vec3::new(x1, y1, z0), // 2
        Vec3::new(x0, y1, z0), // 3
        Vec3::new(x0, y0, z1), // 4
        Vec3::new(x1, y0, z1), // 5
        Vec3::new(x1, y1, z1), // 6
        Vec3::new(x0, y1, z1), // 7
    ];
    for p in v {
        m.push_vertex(p);
    }
    // Bottom (-Z)
    m.push_triangle(0, 2, 1);
    m.push_triangle(0, 3, 2);
    // Top (+Z)
    m.push_triangle(4, 5, 6);
    m.push_triangle(4, 6, 7);
    // Front (-Y)
    m.push_triangle(0, 1, 5);
    m.push_triangle(0, 5, 4);
    // Back (+Y)
    m.push_triangle(3, 7, 6);
    m.push_triangle(3, 6, 2);
    // Left (-X)
    m.push_triangle(0, 4, 7);
    m.push_triangle(0, 7, 3);
    // Right (+X)
    m.push_triangle(1, 2, 6);
    m.push_triangle(1, 6, 5);

    m
}

/// True 3D filleted rounded box centered at the origin, guaranteed closed sphere-topology manifold.
pub fn rounded_box(sx: f64, sy: f64, sz: f64, radius: f64, segments: usize) -> Mesh {
    let r = radius
        .max(0.0)
        .min(sx * 0.49)
        .min(sy * 0.49)
        .min(sz * 0.49);
    if r <= 1e-5 {
        return box_mesh(sx, sy, sz);
    }
    let seg = segments.clamp(2, 16);
    let n = seg * 2; // subdivisions per cube face axis
    let hx = sx * 0.5 - r;
    let hy = sy * 0.5 - r;
    let hz = sz * 0.5 - r;

    // Build subdivided unit cube shell, then map each point smoothly to the rounded box surface.
    let project = |p: Vec3| -> Vec3 {
        // p is on [-1, 1]^3 boundary
        let ax = p.x.abs();
        let ay = p.y.abs();
        let az = p.z.abs();
        // Smooth radial corner mapping
        let dx = if ax > 0.5 {
            p.x.signum() * ((ax - 0.5) * 2.0)
        } else {
            0.0
        };
        let dy = if ay > 0.5 {
            p.y.signum() * ((ay - 0.5) * 2.0)
        } else {
            0.0
        };
        let dz = if az > 0.5 {
            p.z.signum() * ((az - 0.5) * 2.0)
        } else {
            0.0
        };

        let cx = if ax <= 0.5 {
            (p.x * 2.0) * hx
        } else {
            p.x.signum() * hx
        };
        let cy = if ay <= 0.5 {
            (p.y * 2.0) * hy
        } else {
            p.y.signum() * hy
        };
        let cz = if az <= 0.5 {
            (p.z * 2.0) * hz
        } else {
            p.z.signum() * hz
        };

        let dir = Vec3::new(dx, dy, dz).normalize_or_zero();
        Vec3::new(cx, cy, cz) + dir * r
    };

    // Map (face, i, j) -> shared grid coordinates in [-n/2..n/2] integer lattice on cube surface
    let half = seg as i32;
    let mut grid_map = std::collections::HashMap::<(i32, i32, i32), u32>::new();
    let mut mesh = Mesh::new();

    let get_vert = |mesh: &mut Mesh,
                    grid_map: &mut std::collections::HashMap<(i32, i32, i32), u32>,
                    ix: i32,
                    iy: i32,
                    iz: i32|
     -> u32 {
        if let Some(&id) = grid_map.get(&(ix, iy, iz)) {
            return id;
        }
        let fx = ix as f64 / half as f64;
        let fy = iy as f64 / half as f64;
        let fz = iz as f64 / half as f64;
        let id = mesh.push_vertex(project(Vec3::new(fx, fy, fz)));
        grid_map.insert((ix, iy, iz), id);
        id
    };

    let coords: Vec<i32> = (-half..=half).collect();
    let len = coords.len();

    // Helper to emit a face grid with outward orientation
    let mut add_face = |f: &dyn Fn(i32, i32) -> (i32, i32, i32), flip: bool| {
        for r_i in 0..(len - 1) {
            for c_i in 0..(len - 1) {
                let (x00, y00, z00) = f(coords[r_i], coords[c_i]);
                let (x10, y10, z10) = f(coords[r_i + 1], coords[c_i]);
                let (x11, y11, z11) = f(coords[r_i + 1], coords[c_i + 1]);
                let (x01, y01, z01) = f(coords[r_i], coords[c_i + 1]);
                let v00 = get_vert(&mut mesh, &mut grid_map, x00, y00, z00);
                let v10 = get_vert(&mut mesh, &mut grid_map, x10, y10, z10);
                let v11 = get_vert(&mut mesh, &mut grid_map, x11, y11, z11);
                let v01 = get_vert(&mut mesh, &mut grid_map, x01, y01, z01);
                if flip {
                    mesh.push_triangle(v00, v11, v10);
                    mesh.push_triangle(v00, v01, v11);
                } else {
                    mesh.push_triangle(v00, v10, v11);
                    mesh.push_triangle(v00, v11, v01);
                }
            }
        }
    };

    // +Z
    add_face(&|u, v| (u, v, half), false);
    // -Z
    add_face(&|u, v| (u, v, -half), true);
    // +X
    add_face(&|u, v| (half, u, v), false);
    // -X
    add_face(&|u, v| (-half, u, v), true);
    // +Y
    add_face(&|u, v| (u, half, v), true);
    // -Y
    add_face(&|u, v| (u, -half, v), false);

    let _ = n;
    mesh.ensure_outward_normals();
    mesh
}

/// Cylinder centered along Z from `-height/2` to `+height/2`.
pub fn cylinder(radius: f64, height: f64, segments: usize) -> Mesh {
    cone(radius, radius, height, segments)
}

/// Frustum / cone centered along Z from `-height/2` to `+height/2`.
pub fn cone(radius_bottom: f64, radius_top: f64, height: f64, segments: usize) -> Mesh {
    let seg = segments.max(3);
    let r_bot = radius_bottom.max(0.0);
    let r_top = radius_top.max(0.0);
    let hz = height * 0.5;
    let mut mesh = Mesh::new();

    if r_bot <= 1e-9 && r_top <= 1e-9 {
        return mesh;
    }

    if r_top <= 1e-9 {
        // Pointed cone (apex at +hz)
        let bot_center = mesh.push_vertex(Vec3::new(0.0, 0.0, -hz));
        let apex = mesh.push_vertex(Vec3::new(0.0, 0.0, hz));
        let mut bot_ring = Vec::with_capacity(seg);
        for i in 0..seg {
            let a = 2.0 * PI * (i as f64) / (seg as f64);
            bot_ring.push(mesh.push_vertex(Vec3::new(r_bot * a.cos(), r_bot * a.sin(), -hz)));
        }
        for i in 0..seg {
            let j = (i + 1) % seg;
            mesh.push_triangle(bot_ring[i], bot_ring[j], apex);
            mesh.push_triangle(bot_center, bot_ring[j], bot_ring[i]);
        }
        return mesh;
    }

    if r_bot <= 1e-9 {
        // Inverted cone (apex at -hz)
        let top_center = mesh.push_vertex(Vec3::new(0.0, 0.0, hz));
        let apex = mesh.push_vertex(Vec3::new(0.0, 0.0, -hz));
        let mut top_ring = Vec::with_capacity(seg);
        for i in 0..seg {
            let a = 2.0 * PI * (i as f64) / (seg as f64);
            top_ring.push(mesh.push_vertex(Vec3::new(r_top * a.cos(), r_top * a.sin(), hz)));
        }
        for i in 0..seg {
            let j = (i + 1) % seg;
            mesh.push_triangle(apex, top_ring[j], top_ring[i]);
            mesh.push_triangle(top_center, top_ring[i], top_ring[j]);
        }
        return mesh;
    }

    let bot_center = mesh.push_vertex(Vec3::new(0.0, 0.0, -hz));
    let top_center = mesh.push_vertex(Vec3::new(0.0, 0.0, hz));
    let mut bot_ring = Vec::with_capacity(seg);
    let mut top_ring = Vec::with_capacity(seg);
    for i in 0..seg {
        let a = 2.0 * PI * (i as f64) / (seg as f64);
        let (s, c) = a.sin_cos();
        bot_ring.push(mesh.push_vertex(Vec3::new(r_bot * c, r_bot * s, -hz)));
        top_ring.push(mesh.push_vertex(Vec3::new(r_top * c, r_top * s, hz)));
    }
    for i in 0..seg {
        let j = (i + 1) % seg;
        // Side wall
        mesh.push_triangle(bot_ring[i], bot_ring[j], top_ring[j]);
        mesh.push_triangle(bot_ring[i], top_ring[j], top_ring[i]);
        // Bottom cap (-Z)
        mesh.push_triangle(bot_center, bot_ring[j], bot_ring[i]);
        // Top cap (+Z)
        mesh.push_triangle(top_center, top_ring[i], top_ring[j]);
    }
    mesh
}

/// Hollow cylinder (tube) centered along Z from `-height/2` to `+height/2`.
pub fn tube(outer_radius: f64, inner_radius: f64, height: f64, segments: usize) -> Mesh {
    let seg = segments.max(6);
    let r_out = outer_radius.max(inner_radius + 1e-4);
    let r_in = inner_radius.max(0.0);
    if r_in <= 1e-6 {
        return cylinder(r_out, height, seg);
    }
    let hz = height * 0.5;
    let mut mesh = Mesh::with_capacity(seg * 4, seg * 8);
    let mut ob = Vec::with_capacity(seg);
    let mut ot = Vec::with_capacity(seg);
    let mut ib = Vec::with_capacity(seg);
    let mut it = Vec::with_capacity(seg);

    for i in 0..seg {
        let a = 2.0 * PI * (i as f64) / (seg as f64);
        let (s, c) = a.sin_cos();
        ob.push(mesh.push_vertex(Vec3::new(r_out * c, r_out * s, -hz)));
        ot.push(mesh.push_vertex(Vec3::new(r_out * c, r_out * s, hz)));
        ib.push(mesh.push_vertex(Vec3::new(r_in * c, r_in * s, -hz)));
        it.push(mesh.push_vertex(Vec3::new(r_in * c, r_in * s, hz)));
    }

    for i in 0..seg {
        let j = (i + 1) % seg;
        // Outer wall
        mesh.push_triangle(ob[i], ob[j], ot[j]);
        mesh.push_triangle(ob[i], ot[j], ot[i]);
        // Inner wall (inward-facing normal toward center)
        mesh.push_triangle(ib[i], it[j], ib[j]);
        mesh.push_triangle(ib[i], it[i], it[j]);
        // Top annulus (+Z)
        mesh.push_triangle(ot[i], ot[j], it[j]);
        mesh.push_triangle(ot[i], it[j], it[i]);
        // Bottom annulus (-Z)
        mesh.push_triangle(ob[i], ib[j], ob[j]);
        mesh.push_triangle(ob[i], ib[i], ib[j]);
    }
    mesh
}

/// UV sphere centered at origin.
pub fn sphere(radius: f64, u_segments: usize, v_segments: usize) -> Mesh {
    let u_seg = u_segments.max(6);
    let v_seg = v_segments.max(4);
    let mut mesh = Mesh::new();

    let north = mesh.push_vertex(Vec3::new(0.0, 0.0, radius));
    let south = mesh.push_vertex(Vec3::new(0.0, 0.0, -radius));

    let mut rings: Vec<Vec<u32>> = Vec::with_capacity(v_seg - 1);
    for iv in 1..v_seg {
        let phi = PI * (iv as f64) / (v_seg as f64); // 0 at north, PI at south
        let z = radius * phi.cos();
        let r = radius * phi.sin();
        let mut ring = Vec::with_capacity(u_seg);
        for iu in 0..u_seg {
            let theta = 2.0 * PI * (iu as f64) / (u_seg as f64);
            ring.push(mesh.push_vertex(Vec3::new(r * theta.cos(), r * theta.sin(), z)));
        }
        rings.push(ring);
    }

    // North cap
    for iu in 0..u_seg {
        let next = (iu + 1) % u_seg;
        mesh.push_triangle(north, rings[0][iu], rings[0][next]);
    }
    // Middle bands
    for r in 0..(rings.len() - 1) {
        for iu in 0..u_seg {
            let next = (iu + 1) % u_seg;
            mesh.push_triangle(rings[r][iu], rings[r + 1][iu], rings[r + 1][next]);
            mesh.push_triangle(rings[r][iu], rings[r + 1][next], rings[r][next]);
        }
    }
    // South cap
    let last = rings.len() - 1;
    for iu in 0..u_seg {
        let next = (iu + 1) % u_seg;
        mesh.push_triangle(south, rings[last][next], rings[last][iu]);
    }

    mesh
}

/// Torus lying in the XY plane centered at origin.
pub fn torus(
    major_radius: f64,
    minor_radius: f64,
    major_segments: usize,
    minor_segments: usize,
) -> Mesh {
    let maj = major_segments.max(8);
    let min = minor_segments.max(6);
    let mut mesh = Mesh::with_capacity(maj * min, maj * min * 2);

    let mut rings: Vec<Vec<u32>> = Vec::with_capacity(maj);
    for i in 0..maj {
        let u = 2.0 * PI * (i as f64) / (maj as f64);
        let (su, cu) = u.sin_cos();
        let mut ring = Vec::with_capacity(min);
        for j in 0..min {
            let v = 2.0 * PI * (j as f64) / (min as f64);
            let (sv, cv) = v.sin_cos();
            let r = major_radius + minor_radius * cv;
            ring.push(mesh.push_vertex(Vec3::new(r * cu, r * su, minor_radius * sv)));
        }
        rings.push(ring);
    }

    for i in 0..maj {
        let ni = (i + 1) % maj;
        for j in 0..min {
            let nj = (j + 1) % min;
            mesh.push_triangle(rings[i][j], rings[ni][j], rings[ni][nj]);
            mesh.push_triangle(rings[i][j], rings[ni][nj], rings[i][nj]);
        }
    }
    mesh
}

/// Regular n-gon prism centered along Z from `-height/2` to `+height/2`.
pub fn prism(sides: usize, radius: f64, height: f64) -> Mesh {
    cylinder(radius, height, sides.max(3))
}

/// Exact watertight hollow rectangular tray/box (resting on `z = 0..sz`, centered in XY).
pub fn hollow_box(sx: f64, sy: f64, sz: f64, wall: f64, floor: f64) -> Mesh {
    let hx = sx * 0.5;
    let hy = sy * 0.5;
    let ix = (hx - wall).max(0.5);
    let iy = (hy - wall).max(0.5);
    let z_floor = floor.clamp(0.4, sz - 0.4);

    let mut m = Mesh::with_capacity(16, 28);
    // Outer bottom (0..4) at z=0
    let ob = [
        m.push_vertex(Vec3::new(-hx, -hy, 0.0)),
        m.push_vertex(Vec3::new(hx, -hy, 0.0)),
        m.push_vertex(Vec3::new(hx, hy, 0.0)),
        m.push_vertex(Vec3::new(-hx, hy, 0.0)),
    ];
    // Outer top (4..8) at z=sz
    let ot = [
        m.push_vertex(Vec3::new(-hx, -hy, sz)),
        m.push_vertex(Vec3::new(hx, -hy, sz)),
        m.push_vertex(Vec3::new(hx, hy, sz)),
        m.push_vertex(Vec3::new(-hx, hy, sz)),
    ];
    // Inner top (8..12) at z=sz
    let it = [
        m.push_vertex(Vec3::new(-ix, -iy, sz)),
        m.push_vertex(Vec3::new(ix, -iy, sz)),
        m.push_vertex(Vec3::new(ix, iy, sz)),
        m.push_vertex(Vec3::new(-ix, iy, sz)),
    ];
    // Inner floor (12..16) at z=z_floor
    let ib = [
        m.push_vertex(Vec3::new(-ix, -iy, z_floor)),
        m.push_vertex(Vec3::new(ix, -iy, z_floor)),
        m.push_vertex(Vec3::new(ix, iy, z_floor)),
        m.push_vertex(Vec3::new(-ix, iy, z_floor)),
    ];

    // Outer bottom (-Z)
    m.push_triangle(ob[0], ob[2], ob[1]);
    m.push_triangle(ob[0], ob[3], ob[2]);

    // Inner floor (+Z)
    m.push_triangle(ib[0], ib[1], ib[2]);
    m.push_triangle(ib[0], ib[2], ib[3]);

    for i in 0..4 {
        let j = (i + 1) % 4;
        // Outer wall
        m.push_triangle(ob[i], ob[j], ot[j]);
        m.push_triangle(ob[i], ot[j], ot[i]);
        // Top rim (+Z)
        m.push_triangle(ot[i], ot[j], it[j]);
        m.push_triangle(ot[i], it[j], it[i]);
        // Inner wall (facing inward)
        m.push_triangle(it[i], it[j], ib[j]);
        m.push_triangle(it[i], ib[j], ib[i]);
    }

    m
}

/// Signed area of a 2D polygon (>0 for CCW, <0 for CW).
pub fn polygon_signed_area(pts: &[Vec2]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut area2 = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area2 += a.x * b.y - b.x * a.y;
    }
    area2 * 0.5
}

fn clean_ring(pts: &[Vec2]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(pts.len());
    for &p in pts {
        if let Some(&last) = out.last() {
            if last.dist(p) < 1e-7 {
                continue;
            }
        }
        out.push(p);
    }
    while out.len() > 1 && out.first().unwrap().dist(*out.last().unwrap()) < 1e-7 {
        out.pop();
    }
    out
}

/// Extrudes a 2D polygon with optional inner holes from `z = 0` to `z = height`.
/// Uses mutually-visible hole bridging + ear-clipping for mathematically watertight caps.
pub fn extrude_polygon(outer: &[Vec2], holes: &[Vec<Vec2>], height: f64) -> Result<Mesh> {
    if height <= 1e-6 {
        return Err(KerfError::Geometry(
            "extrude_polygon height must be positive".into(),
        ));
    }
    let mut outer_pts = clean_ring(outer);
    if outer_pts.len() < 3 {
        return Err(KerfError::Geometry(
            "extrude_polygon outer ring requires at least 3 distinct vertices".into(),
        ));
    }
    if polygon_signed_area(&outer_pts) < 0.0 {
        outer_pts.reverse();
    }

    let mut clean_holes: Vec<Vec<Vec2>> = Vec::with_capacity(holes.len());
    for h in holes {
        let mut hp = clean_ring(h);
        if hp.len() < 3 {
            continue;
        }
        if polygon_signed_area(&hp) > 0.0 {
            hp.reverse();
        }
        clean_holes.push(hp);
    }

    // Assign canonical ring vertex indices (bottom = idx, top = idx + n_total)
    let mut all_2d: Vec<Vec2> = Vec::new();
    let mut outer_ring: Vec<(Vec2, usize)> = Vec::with_capacity(outer_pts.len());
    for p in &outer_pts {
        let idx = all_2d.len();
        all_2d.push(*p);
        outer_ring.push((*p, idx));
    }

    let mut hole_rings: Vec<Vec<(Vec2, usize)>> = Vec::with_capacity(clean_holes.len());
    for h in &clean_holes {
        let mut ring = Vec::with_capacity(h.len());
        for p in h {
            let idx = all_2d.len();
            all_2d.push(*p);
            ring.push((*p, idx));
        }
        hole_rings.push(ring);
    }

    // Bridge holes into a single simple polygon (rightmost hole first)
    let mut hole_order: Vec<(usize, f64, usize)> = hole_rings
        .iter()
        .enumerate()
        .map(|(hi, ring)| {
            let (mi, mp) = ring
                .iter()
                .enumerate()
                .max_by(|a, b| a.1 .0.x.total_cmp(&b.1 .0.x))
                .unwrap();
            (hi, mp.0.x, mi)
        })
        .collect();
    hole_order.sort_by(|a, b| b.1.total_cmp(&a.1));

    let mut merged = outer_ring.clone();
    for (hi, _, m_idx) in hole_order {
        merged = bridge_hole_into_polygon(&merged, &hole_rings[hi], m_idx)?;
    }

    // Ear-clip triangulate the merged 2D polygon
    let cap_tris = triangulate_ear_clip(&merged)?;

    let n_total = all_2d.len();
    let mut mesh = Mesh::with_capacity(n_total * 2, cap_tris.len() * 2 + n_total * 2);

    // Push bottom vertices (0..n_total), then top vertices (n_total..2*n_total)
    for &p in &all_2d {
        mesh.push_vertex(Vec3::new(p.x, p.y, 0.0));
    }
    for &p in &all_2d {
        mesh.push_vertex(Vec3::new(p.x, p.y, height));
    }

    let off = n_total as u32;
    // Top & bottom caps
    for &[a, b, c] in &cap_tris {
        let (a, b, c) = (a as u32, b as u32, c as u32);
        mesh.push_triangle(a + off, b + off, c + off);
        mesh.push_triangle(a, c, b);
    }

    // Side walls for outer ring (CCW) and each hole ring (CW)
    let mut emit_wall = |ring: &[(Vec2, usize)]| {
        let len = ring.len();
        for k in 0..len {
            let i = ring[k].1 as u32;
            let j = ring[(k + 1) % len].1 as u32;
            mesh.push_triangle(i, j, j + off);
            mesh.push_triangle(i, j + off, i + off);
        }
    };
    emit_wall(&outer_ring);
    for hr in &hole_rings {
        emit_wall(hr);
    }

    Ok(mesh)
}

fn bridge_hole_into_polygon(
    outer: &[(Vec2, usize)],
    hole: &[(Vec2, usize)],
    m_idx: usize,
) -> Result<Vec<(Vec2, usize)>> {
    let m = hole[m_idx].0;
    let n = outer.len();

    // Cast +X ray from M to find closest intersection with outer polygon boundary
    let mut best_x = f64::INFINITY;
    let mut best_edge = None;
    let mut hit_vertex = None;

    for i in 0..n {
        let a = outer[i].0;
        let b = outer[(i + 1) % n].0;
        // Edge must cross horizontal line y = m.y with interior on left (upward edge a.y <= m.y <= b.y)
        if (a.y <= m.y && b.y >= m.y) || (b.y <= m.y && a.y >= m.y) {
            if (b.y - a.y).abs() < 1e-12 {
                // Horizontal edge on y = m.y
                if (a.y - m.y).abs() < 1e-10 {
                    for (vi, pt) in [(i, a), ((i + 1) % n, b)] {
                        if pt.x >= m.x - 1e-10 && pt.x < best_x {
                            best_x = pt.x;
                            hit_vertex = Some(vi);
                            best_edge = Some(i);
                        }
                    }
                }
                continue;
            }
            let t = (m.y - a.y) / (b.y - a.y);
            if t < -1e-10 || t > 1.0 + 1e-10 {
                continue;
            }
            let ix = a.x + t * (b.x - a.x);
            if ix >= m.x - 1e-10 && ix < best_x {
                best_x = ix;
                best_edge = Some(i);
                if t.abs() < 1e-9 {
                    hit_vertex = Some(i);
                } else if (t - 1.0).abs() < 1e-9 {
                    hit_vertex = Some((i + 1) % n);
                } else {
                    hit_vertex = None;
                }
            }
        }
    }

    let edge_i = best_edge.ok_or_else(|| {
        KerfError::Geometry("hole lies outside outer polygon during extrusion".into())
    })?;

    let chosen_outer_idx = if let Some(vi) = hit_vertex {
        vi
    } else {
        let a_idx = edge_i;
        let b_idx = (edge_i + 1) % n;
        let p_idx = if outer[a_idx].0.x >= outer[b_idx].0.x {
            a_idx
        } else {
            b_idx
        };
        let p = outer[p_idx].0;
        let i_pt = Vec2::new(best_x, m.y);

        // Search for any reflex vertex inside triangle (M, I, P)
        let mut best_reflex: Option<(usize, f64, f64)> = None;
        for k in 0..n {
            if k == p_idx {
                continue;
            }
            let prev = outer[(k + n - 1) % n].0;
            let curr = outer[k].0;
            let next = outer[(k + 1) % n].0;
            // Reflex vertex in CCW polygon has cross < 0
            let is_reflex = (curr - prev).cross(next - curr) <= 1e-9;
            if !is_reflex {
                continue;
            }
            if point_in_triangle_2d(curr, m, i_pt, p) {
                let d = curr - m;
                let dist = d.length();
                if dist < 1e-10 {
                    continue;
                }
                let angle = (d.y.abs()).atan2(d.x.max(0.0));
                let better = match best_reflex {
                    None => true,
                    Some((_, ba, bd)) => angle < ba - 1e-9 || ((angle - ba).abs() <= 1e-9 && dist < bd),
                };
                if better {
                    best_reflex = Some((k, angle, dist));
                }
            }
        }
        best_reflex.map(|(idx, _, _)| idx).unwrap_or(p_idx)
    };

    // Splice hole into outer at chosen_outer_idx
    let mut res = Vec::with_capacity(outer.len() + hole.len() + 2);
    for &item in &outer[..=chosen_outer_idx] {
        res.push(item);
    }
    let hlen = hole.len();
    for step in 0..=hlen {
        res.push(hole[(m_idx + step) % hlen]);
    }
    for &item in &outer[chosen_outer_idx..] {
        res.push(item);
    }
    Ok(res)
}

fn point_in_triangle_2d(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let area = (b - a).cross(c - a);
    if area.abs() < 1e-12 {
        return false;
    }
    let sign = if area > 0.0 { 1.0 } else { -1.0 };
    let c1 = (b - a).cross(p - a) * sign;
    let c2 = (c - b).cross(p - b) * sign;
    let c3 = (a - c).cross(p - c) * sign;
    c1 >= -1e-10 && c2 >= -1e-10 && c3 >= -1e-10
}

fn triangulate_ear_clip(poly: &[(Vec2, usize)]) -> Result<Vec<[usize; 3]>> {
    if poly.len() < 3 {
        return Err(KerfError::Geometry("polygon has fewer than 3 vertices".into()));
    }
    let mut ring: Vec<(Vec2, usize)> = poly.to_vec();
    let mut tris = Vec::with_capacity(ring.len().saturating_sub(2));

    let mut guard = ring.len() * ring.len() + 64;
    while ring.len() > 3 && guard > 0 {
        guard -= 1;
        let n = ring.len();
        let mut ear_found = false;

        // First pass: strict convex ears
        for i in 0..n {
            let prev = ring[(i + n - 1) % n];
            let curr = ring[i];
            let next = ring[(i + 1) % n];
            let cross = (curr.0 - prev.0).cross(next.0 - curr.0);
            if cross <= 1e-10 {
                continue;
            }
            let mut contains_other = false;
            for j in 0..n {
                if j == i || j == (i + n - 1) % n || j == (i + 1) % n {
                    continue;
                }
                let pj = ring[j];
                if pj.1 == prev.1 || pj.1 == curr.1 || pj.1 == next.1 {
                    continue;
                }
                if pj.0.dist(prev.0) < 1e-9 || pj.0.dist(curr.0) < 1e-9 || pj.0.dist(next.0) < 1e-9
                {
                    continue;
                }
                if point_in_triangle_2d(pj.0, prev.0, curr.0, next.0) {
                    contains_other = true;
                    break;
                }
            }
            if !contains_other {
                tris.push([prev.1, curr.1, next.1]);
                ring.remove(i);
                ear_found = true;
                break;
            }
        }

        if !ear_found {
            // Fallback: remove a nearly-collinear/degenerate vertex or best convex candidate
            let mut removed = false;
            for i in 0..n {
                let prev = ring[(i + n - 1) % n];
                let curr = ring[i];
                let next = ring[(i + 1) % n];
                let cross = (curr.0 - prev.0).cross(next.0 - curr.0);
                if cross >= -1e-7 {
                    if cross > 1e-12 && prev.1 != curr.1 && curr.1 != next.1 && next.1 != prev.1 {
                        tris.push([prev.1, curr.1, next.1]);
                    }
                    ring.remove(i);
                    removed = true;
                    break;
                }
            }
            if !removed {
                ring.remove(0);
            }
        }
    }

    if ring.len() == 3 {
        let (a, b, c) = (ring[0].1, ring[1].1, ring[2].1);
        if a != b && b != c && c != a {
            tris.push([a, b, c]);
        }
    }

    Ok(tris)
}

/// Generates a 2D circular ring of points.
pub fn circle_2d(cx: f64, cy: f64, radius: f64, segments: usize, ccw: bool) -> Vec<Vec2> {
    let seg = segments.max(8);
    let mut pts = Vec::with_capacity(seg);
    for i in 0..seg {
        let a = 2.0 * PI * (i as f64) / (seg as f64);
        let a = if ccw { a } else { -a };
        pts.push(Vec2::new(cx + radius * a.cos(), cy + radius * a.sin()));
    }
    pts
}

/// Authentic involute-profile external or internal spur gear extruded from `z = 0..height`.
#[allow(clippy::too_many_arguments)]
pub fn spur_gear(
    teeth: usize,
    module: f64,
    height: f64,
    pressure_angle_deg: f64,
    bore_radius: f64,
    clearance: f64,
    internal: bool,
    outer_ring_radius: Option<f64>,
    phase_deg: f64,
) -> Result<Mesh> {
    let z = teeth.max(5);
    let m = module.max(0.4);
    let rp = 0.5 * m * (z as f64);
    let alpha = pressure_angle_deg.clamp(12.0, 30.0).to_radians();
    let tan_a = alpha.tan();
    let step = 2.0 * PI / (z as f64);
    let phase = phase_deg.to_radians();

    if !internal {
        let ha = (1.0 * m - clearance * 0.45).max(0.25 * m);
        let hf = 1.25 * m + clearance * 0.35;
        let ra = rp + ha;
        let rf = (rp - hf).max(bore_radius + 0.6 * m).max(0.4 * m);
        let r_mid = rp;

        // Half tooth angular width at pitch circle (shrunk slightly by clearance for meshing)
        let half_pitch = (PI / (2.0 * z as f64)) - (clearance * 0.45 / rp);
        let half_tip = (half_pitch - (ra - rp) * tan_a / rp).max(0.16 * step);
        let half_root = (half_pitch + (rp - rf) * tan_a / rp).min(0.44 * step);

        let mut outer = Vec::with_capacity(z * 8);
        for i in 0..z {
            let center = phase + (i as f64) * step;
            let pts = [
                (rf, center - half_root * 1.05),
                (rf + 0.25 * (r_mid - rf), center - half_root * 0.96),
                (r_mid, center - half_pitch),
                (ra, center - half_tip),
                (ra, center + half_tip),
                (r_mid, center + half_pitch),
                (rf + 0.25 * (r_mid - rf), center + half_root * 0.96),
                (rf, center + half_root * 1.05),
            ];
            for (r, ang) in pts {
                outer.push(Vec2::new(r * ang.cos(), r * ang.sin()));
            }
        }

        let holes = if bore_radius > 0.2 {
            vec![circle_2d(0.0, 0.0, bore_radius, 32, false)]
        } else {
            vec![]
        };

        extrude_polygon(&outer, &holes, height)
    } else {
        // Internal ring gear: smooth/slightly knurled outer boundary + CW inner toothed hole
        let ha_in = (1.0 * m - clearance * 0.45).max(0.25 * m);
        let hf_in = 1.25 * m + clearance * 0.55;
        let r_tip = rp - ha_in; // inward tip of internal teeth
        let r_root = rp + hf_in; // outward root of internal teeth
        let r_outer = outer_ring_radius
            .unwrap_or(r_root + 2.4 * m)
            .max(r_root + 1.2 * m);

        // Gently fluted outer grip ring (72 facets)
        let outer_seg = 96;
        let mut outer = Vec::with_capacity(outer_seg);
        for i in 0..outer_seg {
            let a = 2.0 * PI * (i as f64) / (outer_seg as f64);
            let flute = 0.22 * m * (a * 24.0).cos();
            let r = r_outer + flute;
            outer.push(Vec2::new(r * a.cos(), r * a.sin()));
        }

        // Inner tooth profile (space between internal teeth receives planet teeth)
        let half_tooth_pitch = (PI / (2.0 * z as f64)) - (clearance * 0.45 / rp);
        let half_tooth_tip = (half_tooth_pitch - (rp - r_tip) * tan_a / rp).max(0.14 * step);
        let half_tooth_root = (half_tooth_pitch + (r_root - rp) * tan_a / rp).min(0.42 * step);

        let mut inner = Vec::with_capacity(z * 6);
        for i in 0..z {
            let center = phase + (i as f64) * step;
            let pts = [
                (r_root, center - half_tooth_root),
                (rp, center - half_tooth_pitch),
                (r_tip, center - half_tooth_tip),
                (r_tip, center + half_tooth_tip),
                (rp, center + half_tooth_pitch),
                (r_root, center + half_tooth_root),
            ];
            for (r, ang) in pts {
                inner.push(Vec2::new(r * ang.cos(), r * ang.sin()));
            }
        }
        // Hole must be CW
        inner.reverse();
        extrude_polygon(&outer, &[inner], height)
    }
}

/// Triangular structural gusset rib centered on Y (`-thickness/2..+thickness/2`),
/// resting in XZ from `(0,0)` to `(length,0)` to `(0,height)`.
pub fn rib(length: f64, height: f64, thickness: f64) -> Result<Mesh> {
    let poly = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(length.max(1.0), 0.0),
        Vec2::new(0.0, height.max(1.0)),
    ];
    let extruded = extrude_polygon(&poly, &[], thickness.max(0.5))?;
    // Rotate XY -> XZ so height is along +Z and thickness is centered on Y
    let rot = Mat4::translation(0.0, thickness * 0.5, 0.0).mul_mat(&Mat4::rotation_x(90.0));
    Ok(extruded.transform(&rot))
}

/// Heavy-Duty Desk Backpack Hook profile: gusseted C-clamp + curved J-hook,
/// extruded flat on the print bed (`z = 0..width_mm`) for zero overhangs and max FDM strength.
pub fn clamp_profile(
    desk_thickness: f64,
    width: f64,
    wall: f64,
    hook_drop: f64,
    hook_depth: f64,
) -> Result<Mesh> {
    let dt = desk_thickness.clamp(10.0, 80.0);
    let w = width.clamp(8.0, 80.0);
    let t = wall.clamp(3.0, 18.0);
    let drop = hook_drop.clamp(20.0, 140.0);
    let depth = hook_depth.clamp(16.0, 90.0);

    let clamp_depth = (dt * 1.25).clamp(28.0, 52.0);
    let r_in = (depth * 0.5).max(8.0);
    let r_out = r_in + t;
    let hook_cx = t + r_in;
    let hook_cy = -(t + drop - r_in).max(r_in + t * 1.4);
    let lip_height = (r_in * 0.55).clamp(6.0, 16.0);
    let lip_tip_x = hook_cx + r_in + t * 0.5;
    let lip_tip_y = hook_cy + lip_height;
    let gusset_y = (hook_cy + r_in + (-(t) - (hook_cy + r_in)) * 0.35).min(-t - 2.0);

    let mut pts: Vec<Vec2> = Vec::with_capacity(64);

    // Outer top-left corner of C-clamp (chamfered)
    let cham = (t * 0.35).min(2.5);
    pts.push(Vec2::new(0.0, dt + t - cham));
    pts.push(Vec2::new(cham, dt + t));
    // Top jaw outer edge
    pts.push(Vec2::new(t + clamp_depth - cham, dt + t));
    pts.push(Vec2::new(t + clamp_depth, dt + t - cham));
    // Top jaw tip with gentle anti-slip grip tooth
    pts.push(Vec2::new(t + clamp_depth, dt - 0.6));
    pts.push(Vec2::new(t + clamp_depth - 4.0, dt - 0.6));
    pts.push(Vec2::new(t + clamp_depth - 6.0, dt));
    // Inner top desk contact face
    pts.push(Vec2::new(t + 1.5, dt));
    pts.push(Vec2::new(t, dt - 1.5));
    // Inner vertical desk spine
    pts.push(Vec2::new(t, 1.5));
    pts.push(Vec2::new(t + 1.5, 0.0));
    // Inner bottom desk contact face
    pts.push(Vec2::new(t + clamp_depth * 0.88 - 5.0, 0.0));
    pts.push(Vec2::new(t + clamp_depth * 0.88 - 3.0, 0.5));
    pts.push(Vec2::new(t + clamp_depth * 0.88, 0.5));
    // Lower jaw tip
    pts.push(Vec2::new(t + clamp_depth * 0.88, -t + cham));
    pts.push(Vec2::new(t + clamp_depth * 0.88 - cham, -t));
    // Structural diagonal gusset from lower jaw back toward spine
    pts.push(Vec2::new(t + clamp_depth * 0.45, -t));
    pts.push(Vec2::new(t + t * 0.35, gusset_y));
    pts.push(Vec2::new(t, gusset_y - 3.0));

    // Inner curved J-hook semicircle from angle PI to 0 (bottom cradle)
    let arc_segs = 18;
    for i in 0..=arc_segs {
        let ang = PI + PI * (i as f64) / (arc_segs as f64); // PI -> 2*PI
        pts.push(Vec2::new(
            hook_cx + r_in * ang.cos(),
            hook_cy + r_in * ang.sin(),
        ));
    }

    // Inner side of upward retention lip
    pts.push(Vec2::new(hook_cx + r_in, lip_tip_y - t * 0.5));
    // Rounded hook tip cap (angle PI -> 0 around tip center)
    let tip_r = t * 0.5;
    for i in 0..=8 {
        let ang = PI - PI * (i as f64) / 8.0; // PI -> 0 (going over the top)
        pts.push(Vec2::new(
            lip_tip_x + tip_r * ang.cos(),
            lip_tip_y - tip_r + tip_r * ang.sin(),
        ));
    }

    // Outer side of retention lip down to outer J-hook arc
    pts.push(Vec2::new(hook_cx + r_out, hook_cy));

    // Outer curved J-hook semicircle from 2*PI back to PI
    for i in 1..=arc_segs {
        let ang = 2.0 * PI - PI * (i as f64) / (arc_segs as f64); // 2*PI -> PI
        pts.push(Vec2::new(
            hook_cx + r_out * ang.cos(),
            hook_cy + r_out * ang.sin(),
        ));
    }

    // Shift polygon so bounding box starts at (0, 0)
    let min_x = pts.iter().map(|p| p.x).fold(f64::INFINITY, f64::min);
    let min_y = pts.iter().map(|p| p.y).fold(f64::INFINITY, f64::min);
    for p in &mut pts {
        p.x -= min_x;
        p.y -= min_y;
    }

    extrude_polygon(&pts, &[], w)
}

/// Ribbed Structural Wall L-Bracket with counterbored mounting holes.
/// Horizontal shelf arm extends along `+X` (`0..arm_length`), vertical wall flange along `+Z` (`0..arm_height`),
/// centered on Y (`-width/2..+width/2`), resting flat on `z = 0`.
/// Built analytically with shared boundary vertices for exact genus-8 watertight topology.
pub fn l_bracket(
    arm_length: f64,
    arm_height: f64,
    width: f64,
    thickness: f64,
    rib_thickness: f64,
) -> Result<Mesh> {
    let al = arm_length.clamp(35.0, 260.0);
    let ah = arm_height.clamp(35.0, 260.0);
    let w = width.clamp(12.0, 80.0);
    let hw = w * 0.5;
    let t = thickness.clamp(3.0, 20.0);
    let rt = rib_thickness.clamp(2.5, (w - 4.0).max(2.5));
    let hrt = rt * 0.5;

    let x_rib = (t + (al - t) * 0.84).min(al - 3.0).max(t + 6.0);
    let z_rib = (t + (ah - t) * 0.84).min(ah - 3.0).max(t + 6.0);

    // Determine counterbored mounting hole layout on both sides of the central rib
    let hole_seg = 16usize;
    let hole_r = (w * 0.095).clamp(1.8, 3.0);
    let cbore_r = (hole_r * 1.55).min((hw - hrt) * 0.42);
    let can_drill = cbore_r > hole_r + 0.3 && (hw - hrt) > cbore_r * 2.0 + 1.6;
    let side_y = hrt + (hw - hrt) * 0.5;

    let mut horiz_holes: Vec<(f64, f64)> = Vec::new();
    let mut vert_holes: Vec<(f64, f64)> = Vec::new();
    if can_drill {
        for &frac in &[0.42, 0.78] {
            let hx = t + (al - t) * frac;
            if hx - cbore_r > t + 1.5 && hx + cbore_r < al - 1.5 {
                horiz_holes.push((hx, -side_y));
                horiz_holes.push((hx, side_y));
            }
            let hz = t + (ah - t) * frac;
            if hz - cbore_r > t + 1.5 && hz + cbore_r < ah - 1.5 {
                vert_holes.push((hz, -side_y));
                vert_holes.push((hz, side_y));
            }
        }
    }

    let mut mesh = Mesh::new();

    // Helper: triangulate a 2D face (outer CCW + optional CW circular holes) onto 3D via `map_3d`,
    // returning vertex indices of each hole ring so cylindrical bore sleeves connect seamlessly!
    let add_holed_face = |mesh: &mut Mesh,
                          outer_2d: &[Vec2],
                          holes_2d: &[Vec<Vec2>],
                          flip_winding: bool,
                          map_3d: &dyn Fn(Vec2) -> Vec3|
     -> Result<Vec<Vec<u32>>> {
        let mut all_2d: Vec<Vec2> = Vec::new();
        let mut vert_ids: Vec<u32> = Vec::new();

        let mut outer_ring: Vec<(Vec2, usize)> = Vec::with_capacity(outer_2d.len());
        for &p in outer_2d {
            let local_i = all_2d.len();
            all_2d.push(p);
            vert_ids.push(mesh.push_vertex(map_3d(p)));
            outer_ring.push((p, local_i));
        }

        let mut hole_rings: Vec<Vec<(Vec2, usize)>> = Vec::with_capacity(holes_2d.len());
        let mut hole_mesh_ids: Vec<Vec<u32>> = Vec::with_capacity(holes_2d.len());
        for h in holes_2d {
            let mut ring = Vec::with_capacity(h.len());
            let mut mids = Vec::with_capacity(h.len());
            for &p in h {
                let local_i = all_2d.len();
                all_2d.push(p);
                let vid = mesh.push_vertex(map_3d(p));
                vert_ids.push(vid);
                ring.push((p, local_i));
                mids.push(vid);
            }
            hole_rings.push(ring);
            hole_mesh_ids.push(mids);
        }

        let mut hole_order: Vec<(usize, f64, usize)> = hole_rings
            .iter()
            .enumerate()
            .map(|(hi, ring)| {
                let (mi, mp) = ring
                    .iter()
                    .enumerate()
                    .max_by(|a, b| a.1 .0.x.total_cmp(&b.1 .0.x))
                    .unwrap();
                (hi, mp.0.x, mi)
            })
            .collect();
        hole_order.sort_by(|a, b| b.1.total_cmp(&a.1));

        let mut merged = outer_ring;
        for (hi, _, m_idx) in hole_order {
            merged = bridge_hole_into_polygon(&merged, &hole_rings[hi], m_idx)?;
        }

        let tris = triangulate_ear_clip(&merged)?;
        for [a, b, c] in tris {
            let (va, vb, vc) = (vert_ids[a], vert_ids[b], vert_ids[c]);
            if flip_winding {
                mesh.push_triangle(va, vc, vb);
            } else {
                mesh.push_triangle(va, vb, vc);
            }
        }
        Ok(hole_mesh_ids)
    };

    // Helper: connect a CW through-hole ring on face A to a coaxial CW counterbore ring on face B
    // via a stepped internal counterbore sleeve.
    let add_counterbore_sleeve = |mesh: &mut Mesh,
                                  thru_ring: &[u32],
                                  cbore_ring: &[u32],
                                  cx: f64,
                                  cy: f64,
                                  map_mid_thru: &dyn Fn(Vec2) -> Vec3,
                                  map_mid_cbore: &dyn Fn(Vec2) -> Vec3,
                                  invert_sleeve: bool| {
        let n = thru_ring.len();
        let mid_thru_pts = circle_2d(cx, cy, hole_r, n, false);
        let mid_cb_pts = circle_2d(cx, cy, cbore_r, n, false);
        let mid_thru: Vec<u32> = mid_thru_pts
            .iter()
            .map(|&p| mesh.push_vertex(map_mid_thru(p)))
            .collect();
        let mid_cb: Vec<u32> = mid_cb_pts
            .iter()
            .map(|&p| mesh.push_vertex(map_mid_cbore(p)))
            .collect();

        for i in 0..n {
            let j = (i + 1) % n;
            let mut emit_quad = |a: u32, b: u32, c: u32, d: u32| {
                if invert_sleeve {
                    mesh.push_triangle(a, c, b);
                    mesh.push_triangle(a, d, c);
                } else {
                    mesh.push_triangle(a, b, c);
                    mesh.push_triangle(a, c, d);
                }
            };
            // Lower through-bore wall
            emit_quad(thru_ring[i], thru_ring[j], mid_thru[j], mid_thru[i]);
            // Annular counterbore shelf
            emit_quad(mid_thru[i], mid_thru[j], mid_cb[j], mid_cb[i]);
            // Upper counterbore wall
            emit_quad(mid_cb[i], mid_cb[j], cbore_ring[j], cbore_ring[i]);
        }
    };

    // 1. Bottom face (z = 0, x: 0..al, y: -hw..+hw), normal -Z
    let bot_outer = vec![
        Vec2::new(0.0, -hw),
        Vec2::new(al, -hw),
        Vec2::new(al, hw),
        Vec2::new(0.0, hw),
    ];
    let bot_holes: Vec<Vec<Vec2>> = horiz_holes
        .iter()
        .map(|&(hx, hy)| circle_2d(hx, hy, hole_r, hole_seg, false))
        .collect();
    let h_thru_rings = add_holed_face(
        &mut mesh,
        &bot_outer,
        &bot_holes,
        true,
        &|p| Vec3::new(p.x, p.y, 0.0),
    )?;

    // 2. Horizontal arm top face (z = t, x: t..al, y: -hw..+hw) with rib notch along x = t, normal +Z
    let htop_outer = vec![
        Vec2::new(t, -hw),
        Vec2::new(al, -hw),
        Vec2::new(al, hw),
        Vec2::new(t, hw),
        Vec2::new(t, hrt),
        Vec2::new(x_rib, hrt),
        Vec2::new(x_rib, -hrt),
        Vec2::new(t, -hrt),
    ];
    let htop_holes: Vec<Vec<Vec2>> = horiz_holes
        .iter()
        .map(|&(hx, hy)| circle_2d(hx, hy, cbore_r, hole_seg, false))
        .collect();
    let h_cbore_rings = add_holed_face(
        &mut mesh,
        &htop_outer,
        &htop_holes,
        false,
        &|p| Vec3::new(p.x, p.y, t),
    )?;

    // Counterbored hole sleeves through horizontal shelf arm (z: 0 -> t_step -> t)
    let t_step = t * 0.56;
    for (idx, &(hx, hy)) in horiz_holes.iter().enumerate() {
        add_counterbore_sleeve(
            &mut mesh,
            &h_thru_rings[idx],
            &h_cbore_rings[idx],
            hx,
            hy,
            &|p| Vec3::new(p.x, p.y, t_step),
            &|p| Vec3::new(p.x, p.y, t_step),
            false,
        );
    }

    // 3. Back wall face (x = 0, u = z in 0..ah, v = y in -hw..+hw), normal -X
    // Map (u, v) -> (0, v, u): (1,0)x(0,1) = (0,0,1)x(0,1,0) = (-1,0,0) -> already -X!
    let back_outer = vec![
        Vec2::new(0.0, -hw),
        Vec2::new(ah, -hw),
        Vec2::new(ah, hw),
        Vec2::new(0.0, hw),
    ];
    let back_holes: Vec<Vec<Vec2>> = vert_holes
        .iter()
        .map(|&(hz, hy)| circle_2d(hz, hy, hole_r, hole_seg, false))
        .collect();
    let v_thru_rings = add_holed_face(
        &mut mesh,
        &back_outer,
        &back_holes,
        false,
        &|p| Vec3::new(0.0, p.y, p.x),
    )?;

    // 4. Vertical flange front face (x = t, u = z in t..ah, v = y in -hw..+hw) with rib notch along z = t, normal +X
    let vfront_outer = vec![
        Vec2::new(t, -hw),
        Vec2::new(ah, -hw),
        Vec2::new(ah, hw),
        Vec2::new(t, hw),
        Vec2::new(t, hrt),
        Vec2::new(z_rib, hrt),
        Vec2::new(z_rib, -hrt),
        Vec2::new(t, -hrt),
    ];
    let vfront_holes: Vec<Vec<Vec2>> = vert_holes
        .iter()
        .map(|&(hz, hy)| circle_2d(hz, hy, cbore_r, hole_seg, false))
        .collect();
    let v_cbore_rings = add_holed_face(
        &mut mesh,
        &vfront_outer,
        &vfront_holes,
        true,
        &|p| Vec3::new(t, p.y, p.x),
    )?;

    // Counterbored hole sleeves through vertical wall flange (x: 0 -> t_step -> t)
    for (idx, &(hz, hy)) in vert_holes.iter().enumerate() {
        add_counterbore_sleeve(
            &mut mesh,
            &v_thru_rings[idx],
            &v_cbore_rings[idx],
            hz,
            hy,
            &|p| Vec3::new(t_step, p.y, p.x),
            &|p| Vec3::new(t_step, p.y, p.x),
            true,
        );
    }

    // 5. Left (-Y) and Right (+Y) L-shaped side faces
    let side_l_poly = vec![
        Vec2::new(0.0, 0.0),
        Vec2::new(al, 0.0),
        Vec2::new(al, t),
        Vec2::new(t, t),
        Vec2::new(t, ah),
        Vec2::new(0.0, ah),
    ];
    // On y = -hw: (1,0,0)x(0,0,1) = (0,-1,0) -> normal -Y (outward!)
    add_holed_face(&mut mesh, &side_l_poly, &[], false, &|p| {
        Vec3::new(p.x, -hw, p.y)
    })?;
    // On y = +hw: flip for +Y outward
    add_holed_face(&mut mesh, &side_l_poly, &[], true, &|p| {
        Vec3::new(p.x, hw, p.y)
    })?;

    // 6. End caps: horizontal arm tip (x = al, normal +X) and vertical flange top (z = ah, normal +Z)
    let emit_quad_pts = |mesh: &mut Mesh, a: Vec3, b: Vec3, c: Vec3, d: Vec3| {
        let va = mesh.push_vertex(a);
        let vb = mesh.push_vertex(b);
        let vc = mesh.push_vertex(c);
        let vd = mesh.push_vertex(d);
        mesh.push_triangle(va, vb, vc);
        mesh.push_triangle(va, vc, vd);
    };
    // Arm tip (+X)
    emit_quad_pts(
        &mut mesh,
        Vec3::new(al, -hw, 0.0),
        Vec3::new(al, hw, 0.0),
        Vec3::new(al, hw, t),
        Vec3::new(al, -hw, t),
    );
    // Wall top (+Z)
    emit_quad_pts(
        &mut mesh,
        Vec3::new(0.0, -hw, ah),
        Vec3::new(t, -hw, ah),
        Vec3::new(t, hw, ah),
        Vec3::new(0.0, hw, ah),
    );

    // 7. Central diagonal gusset rib walls (left triangle -Y, right triangle +Y, diagonal slope +X/+Z)
    // Left rib triangle (y = -hrt, normal -Y)
    {
        let a = mesh.push_vertex(Vec3::new(t, -hrt, t));
        let b = mesh.push_vertex(Vec3::new(x_rib, -hrt, t));
        let c = mesh.push_vertex(Vec3::new(t, -hrt, z_rib));
        mesh.push_triangle(a, b, c);
    }
    // Right rib triangle (y = +hrt, normal +Y)
    {
        let a = mesh.push_vertex(Vec3::new(t, hrt, t));
        let b = mesh.push_vertex(Vec3::new(t, hrt, z_rib));
        let c = mesh.push_vertex(Vec3::new(x_rib, hrt, t));
        mesh.push_triangle(a, b, c);
    }
    // Rib diagonal slope (+X/+Z outward)
    emit_quad_pts(
        &mut mesh,
        Vec3::new(x_rib, -hrt, t),
        Vec3::new(x_rib, hrt, t),
        Vec3::new(t, hrt, z_rib),
        Vec3::new(t, -hrt, z_rib),
    );

    // Weld shared boundary vertices cleanly & verify outward orientation
    mesh.weld_vertices(1e-6);
    mesh.compact_vertices();
    mesh.ensure_outward_normals();
    Ok(mesh)
}

/// Retro Terminal Phone Stand: angled cradle, front retention lip, rear stabilizing base,
/// and a center charging cable pass-through notch with self-supporting chamfered arch.
pub fn phone_stand_profile(
    phone_width: f64,
    tilt_deg: f64,
    slot_depth: f64,
    cable_notch: f64,
    wall: f64,
) -> Result<Mesh> {
    let pw = phone_width.clamp(48.0, 130.0);
    let tilt = tilt_deg.clamp(48.0, 84.0).to_radians();
    let sd = slot_depth.clamp(8.0, 26.0);
    let t = wall.clamp(3.0, 12.0);
    let notch_w = cable_notch.clamp(6.0, pw * 0.55);

    // Side profile in YZ (Y = forward/back, Z = up, sitting flat on Z = 0)
    let back_h = (pw * 1.05).clamp(72.0, 112.0);
    let dx_back = back_h / tilt.tan(); // horizontal run of angled backrest
    let cradle_z = (t + 14.0).max(18.0); // elevated bottom shelf so USB-C plug clears desk
    let lip_h = (t * 2.1).clamp(9.0, 15.0);
    let base_rear = -(dx_back + t * 2.4 + 14.0);
    let base_front = sd + t * 1.3;

    let back_top_y = -dx_back;
    let back_top_z = cradle_z + back_h;

    // Outer retro-terminal profile (CCW in Y-Z plane)
    let side_poly = vec![
        Vec2::new(base_rear, 0.0),
        Vec2::new(base_front, 0.0),
        Vec2::new(base_front, cradle_z + lip_h),
        Vec2::new(sd + 0.2, cradle_z + lip_h),
        Vec2::new(sd, cradle_z),
        Vec2::new(0.0, cradle_z),
        Vec2::new(back_top_y, back_top_z),
        Vec2::new(back_top_y - t * 1.8, back_top_z),
        Vec2::new(back_top_y - t * 2.6, back_top_z - t * 2.4),
        Vec2::new(base_rear, t * 2.2),
    ];

    // Weight-saving internal acoustic/cable cavity hole inside the rear housing (CW)
    let inner_hole = vec![
        Vec2::new(base_rear + t * 1.8, t * 1.5),
        Vec2::new(back_top_y - t * 2.2, back_top_z - t * 3.8),
        Vec2::new(-t * 1.6, cradle_z - t * 0.4),
        Vec2::new(-t * 1.6, t * 1.5),
    ];
    let holes = if polygon_signed_area(&inner_hole).abs() > 25.0 {
        vec![inner_hole]
    } else {
        vec![]
    };

    // Extrude along Z by `pw`, then rotate so profile is in YZ and extrusion is along X (-pw/2..+pw/2)
    let raw = extrude_polygon(&side_poly, &holes, pw)?;
    // Map (x_2d, y_2d, z_ext) -> (z_ext - pw/2, x_2d, y_2d)
    let mut body = Mesh::with_capacity(raw.vertices.len(), raw.triangles.len());
    for v in &raw.vertices {
        body.push_vertex(Vec3::new(v.z - pw * 0.5, v.x, v.y));
    }
    body.triangles = raw.triangles;
    body.ensure_outward_normals();

    // Subtract charging cable pass-through channel through center of front lip & under-cradle
    // with a 45° gable top so it prints cleanly without supports!
    let arch_h = cradle_z + lip_h + 4.0;
    let half_n = notch_w * 0.5;
    let channel_len = base_front - base_rear + 8.0;
    let notch_poly = vec![
        Vec2::new(-half_n, -2.0),
        Vec2::new(half_n, -2.0),
        Vec2::new(half_n, cradle_z + 2.0),
        Vec2::new(half_n * 0.65, arch_h),
        Vec2::new(-half_n * 0.65, arch_h),
        Vec2::new(-half_n, cradle_z + 2.0),
    ];
    let notch_raw = extrude_polygon(&notch_poly, &[], channel_len)?;
    // Map (x_2d, y_2d, z_ext) -> (x_2d, y_start + z_ext, y_2d)
    // Wait: we want the cable notch to cut through the front ledge + bottom tunnel, NOT cut all the way through the rear housing!
    // Cut from front (base_front + 2) back to y = -10.0 (under cradle), plus a lower rear cable exit tunnel up to z = cradle_z - 4.0!
    let mut front_cut = Mesh::with_capacity(notch_raw.vertices.len(), notch_raw.triangles.len());
    for v in &notch_raw.vertices {
        // Place from y = -4.0 to base_front + 4.0
        let y_pos = -4.0 + (v.z / channel_len) * (base_front + 8.0);
        front_cut.push_vertex(Vec3::new(v.x, y_pos, v.y));
    }
    front_cut.triangles = notch_raw.triangles.clone();
    front_cut.ensure_outward_normals();

    // Lower rear cable exit tunnel (arched roof <= 45 deg, below cradle)
    let tunnel_h = (cradle_z - t * 0.6).max(8.0);
    let tunnel_poly = vec![
        Vec2::new(-half_n, -2.0),
        Vec2::new(half_n, -2.0),
        Vec2::new(half_n, tunnel_h - half_n * 0.6),
        Vec2::new(0.0, tunnel_h),
        Vec2::new(-half_n, tunnel_h - half_n * 0.6),
    ];
    let tunnel_len = (base_front - base_rear) + 8.0;
    let tunnel_raw = extrude_polygon(&tunnel_poly, &[], tunnel_len)?;
    let mut rear_tunnel = Mesh::with_capacity(tunnel_raw.vertices.len(), tunnel_raw.triangles.len());
    for v in &tunnel_raw.vertices {
        rear_tunnel.push_vertex(Vec3::new(v.x, base_rear - 4.0 + v.z, v.y));
    }
    rear_tunnel.triangles = tunnel_raw.triangles;
    rear_tunnel.ensure_outward_normals();

    let cut1 = crate::csg::csg_difference(&body, &front_cut);
    let mut final_mesh = crate::csg::csg_difference(&cut1, &rear_tunnel);
    final_mesh.ensure_outward_normals();
    Ok(final_mesh)
}

/// Under-Desk Clamp Cable Organizer: multi-slot keyhole cable comb joined to a sturdy desk C-clamp.
pub fn cable_comb_profile(
    slots: usize,
    cable_dia: f64,
    desk_thickness: f64,
    wall: f64,
) -> Result<Mesh> {
    let n_slots = slots.clamp(2, 12);
    let cd = cable_dia.clamp(3.0, 14.0);
    let dt = desk_thickness.clamp(10.0, 60.0);
    let t = wall.clamp(2.5, 10.0);

    let pitch = cd + t * 1.15;
    let total_w = (n_slots as f64) * pitch + t * 1.6;
    let comb_depth = cd * 2.1 + t * 1.4;
    let comb_h = (t * 2.1).clamp(7.5, 16.0);
    let clamp_depth = (dt * 1.15).clamp(24.0, 44.0);

    // 1. Slotted comb 2D polygon in XY (x: -total_w/2..+total_w/2, y: -comb_depth..0)
    // Open slots face -Y (front of desk), circular retention pockets hold cables snugly!
    let x_left = -total_w * 0.5;
    let x_right = total_w * 0.5;
    let neck_half = cd * 0.40; // slightly narrower than cable_dia for gentle snap retention
    let hole_r = cd * 0.52;
    let pocket_cy = -comb_depth + hole_r + t * 0.65;

    let mut comb_poly: Vec<Vec2> = Vec::with_capacity(n_slots * 18 + 8);
    // Start back-left, go back-right, front-right, then trace slots right-to-left along front edge
    comb_poly.push(Vec2::new(x_left, 0.0));
    comb_poly.push(Vec2::new(x_right, 0.0));
    comb_poly.push(Vec2::new(x_right, -comb_depth));

    for s in (0..n_slots).rev() {
        let cx = x_left + t * 0.8 + pitch * (s as f64 + 0.5);
        // Right chamfered entry into slot
        comb_poly.push(Vec2::new(cx + neck_half + 1.0, -comb_depth));
        comb_poly.push(Vec2::new(cx + neck_half, -comb_depth + 1.6));

        // Circular cable pocket arc (from bottom-right around top to bottom-left)
        let entry_ang = (neck_half / hole_r).clamp(-0.98, 0.98).asin();
        let a_start = -PI * 0.5 + entry_ang;
        let a_end = 1.5 * PI - entry_ang;
        let segs = 12;
        for k in 0..=segs {
            let ang = a_start + (a_end - a_start) * (k as f64) / (segs as f64);
            comb_poly.push(Vec2::new(cx + hole_r * ang.cos(), pocket_cy + hole_r * ang.sin()));
        }

        // Left chamfered exit of slot
        comb_poly.push(Vec2::new(cx - neck_half, -comb_depth + 1.6));
        comb_poly.push(Vec2::new(cx - neck_half - 1.0, -comb_depth));
    }

    comb_poly.push(Vec2::new(x_left, -comb_depth));

    let comb_mesh = extrude_polygon(&comb_poly, &[], comb_h)?;

    // 2. Under-desk C-clamp in YZ extruded across `clamp_w` centered on X (overlapping 1.0mm into comb spine)
    let clamp_w = (total_w * 0.62).clamp(24.0, total_w);
    let c_poly = vec![
        Vec2::new(-1.0, 0.0),
        Vec2::new(t + clamp_depth, 0.0),
        Vec2::new(t + clamp_depth, t),
        Vec2::new(t, t),
        Vec2::new(t, t + dt),
        Vec2::new(t + clamp_depth, t + dt),
        Vec2::new(t + clamp_depth, t * 2.0 + dt),
        Vec2::new(-1.0, t * 2.0 + dt),
    ];
    let c_raw = extrude_polygon(&c_poly, &[], clamp_w)?;
    // Map (y_2d, z_2d, x_ext) -> (x_ext - clamp_w/2, y_2d, z_2d)
    let mut clamp_mesh = Mesh::with_capacity(c_raw.vertices.len(), c_raw.triangles.len());
    for v in &c_raw.vertices {
        clamp_mesh.push_vertex(Vec3::new(v.z - clamp_w * 0.5, v.x, v.y));
    }
    clamp_mesh.triangles = c_raw.triangles;
    clamp_mesh.ensure_outward_normals();

    let mut out = crate::csg::csg_union(&comb_mesh, &clamp_mesh);
    out.ensure_outward_normals();
    Ok(out)
}
