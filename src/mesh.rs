use glam::{Vec2, Vec3};
use crate::shape::{Shape, Hit};
use crate::material::{Material};

struct TriangleHit {
    t: f32,
    beta: f32,
    gamma: f32,
}

#[derive(Default)]
pub struct Mesh {
    pub vertices: Vec<Vec3>, // the vertex table: one point per vertex
    pub triangles: Vec<[usize; 3]>, // the index table: three vertex indices per face
    pub normals: Vec<Vec3>, // optional: one per vertex (same length as vertices)
    pub uvs: Vec<Vec2>, // optional: one (u, v) per vertex
    pub material: Material, // the same for all triangles
}
impl Mesh {
    fn corners(&self, t: usize) -> [Vec3; 3] { // the three points of triangle t
        let [i, j, k] = self.triangles[t];
        [self.vertices[i], self.vertices[j], self.vertices[k]]
    }
    fn face_normal(&self, t: usize) -> Vec3 {
        let [a, b, c] = self.corners(t);
        (b - a).cross(c - a).normalize() // CCW (a, b, c) -> points out
    }
    fn compute_vertex_normals(&mut self) {
        let mut n = vec![Vec3::ZERO; self.vertices.len()];
        for (t, tri) in self.triangles.iter().enumerate() {
            let [a, b, c] = self.corners(t);
            let fnorm = (b - a).cross(c - a); // NOT normalized: length = 2 x area
            for &v in tri { n[v] += fnorm; } // every corner collects its face
        }
        self.normals = n.iter().map(|v| v.normalize()).collect();
    }
    fn uv_at(&self, hit: &TriangleHit, triangle: usize) -> Vec2 {
        let [a, b, c] = self.triangles[triangle];
        let alpha = 1.0 - hit.beta - hit.gamma;
        alpha * self.uvs[a] + hit.beta * self.uvs[b] + hit.gamma * self.uvs[c]
    }
}
impl Shape for Mesh {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut best: Option<Hit> = None;
        let mut closest = t_max;
        for t in 0..self.triangles.len() {
            let [a, b, c] = self.corners(t);
            if let Some(triangle_hit) = hit_triangle(a, b, c, e, d, t_min, closest) {
                closest = triangle_hit.t; // only nearer hits from now on
                best = Some(Hit { t: triangle_hit.t, p: e + triangle_hit.t * d,
                    n: interpolate_normal(self, &triangle_hit, t), material: self.material.clone(), uv: self.uv_at(&triangle_hit, t) });
            }
        }
        best
    }
}
fn hit_triangle(a: Vec3, b: Vec3, c: Vec3, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<TriangleHit> {
    let e1 = b - a; // the two edge vectors
    let e2 = c - a;
    let p = d.cross(e2);
    let det = e1.dot(p); // = the determinant of the 3x3 system
    if det.abs() < 1e-8 { return None; } // ray parallel to the plane
    let inv = 1.0 / det;
    let s = e - a;
    let beta = s.dot(p) * inv; // Cramer's rule, one unknown at a time ...
    if beta < 0.0 || beta > 1.0 { return None; }
    let q = s.cross(e1);
    let gamma = d.dot(q) * inv; // ... bailing out as soon as one fails
    if gamma < 0.0 || beta + gamma > 1.0 { return None; }
    let t = e2.dot(q) * inv;
    if t < t_min || t > t_max { return None; }
    Some(TriangleHit { t, beta, gamma })
}

fn interpolate_normal(mesh: &Mesh, h: &TriangleHit, t: usize) -> Vec3 {
    if mesh.normals.is_empty() { // flat shading
        return mesh.face_normal(t);
    }
    let [i, j, k] = mesh.triangles[t];
    let alpha = 1.0 - h.beta - h.gamma;
    let n = alpha * mesh.normals[i]
    + h.beta * mesh.normals[j]
    + h.gamma * mesh.normals[k];
    n.normalize() // the blend is < 1 long
}

pub fn load_obj(text: &str) -> Mesh {
    let mut mesh = Mesh::default();
    for line in text.lines() {
        let mut w = line.split_whitespace();
        match w.next() {
            Some("v") => {
                let p: Vec<f32> = w.map(|s| s.parse().unwrap()).collect();
                mesh.vertices.push(Vec3::new(p[0], p[1], p[2]));
            }
            Some("f") => {
                let idx: Vec<usize> = w.map(|s| s.split('/').next().unwrap() // "7/3/2" -> "7"
                .parse::<usize>().unwrap() - 1) // 1-based -> 0-based
                .collect();
                
                for i in 1..idx.len() - 1 { // fan: polygon -> triangles
                    mesh.triangles.push([idx[0], idx[i], idx[i + 1]]);
                }
            }
            _ => {} // vt, vn, #, g, usemtl ... ignored for now
        }
    }
    mesh
}