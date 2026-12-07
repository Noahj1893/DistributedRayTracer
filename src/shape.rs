use glam::{Vec3, Vec2};
use crate::material::Material;

pub struct Hit {
    pub t: f32,  // ray parameter at the hit
    pub p: Vec3, // hit point = e + t * d
    pub n: Vec3, // unit surface normal at p
    pub uv: Vec2,
    pub material: Material
}
pub trait Shape {
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit>;
}