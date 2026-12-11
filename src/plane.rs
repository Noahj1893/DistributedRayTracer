use glam::{ Vec3, Vec2};
use crate::shape::{Shape, Hit};
use crate::material::{Material};

#[derive(Clone)]
pub struct Plane {
    pub a: Vec3, // point on plane
    pub n: Vec3, // normal vector
    pub material: Material,
}

impl Shape for Plane { // center c, radius r
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let denom = d.dot(self.n);
        if denom.abs() < 1e-6 { return None; } // the ray

        let t = (self.a - e).dot(self.n) / denom; // near root first
        if t < t_min || t > t_max { return None; }
        let n = if denom < 0.0 { self.n } else { -self.n }; // face the ray
        let p = e + t * d;
        Some(Hit { t, p, n, material: self.material.clone(), uv: Vec2::new(p.x, p.z) })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;
    use crate::material::{Color};

    #[test]
    fn test_hit() {
        let plane = Plane { 
            a: vec3(0.0, 0.0, -5.0), 
            n: vec3(0.0, 0.0, 1.0), 
            material: Material { 
                diffuse: Color { r: 1.0, g: 0.0, b: 0.0 }, 
                specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
                shininess: 32.0, fuzziness: false, reflective: false, roughness: 0.0, texture: None } };
        let e = vec3(0.0, 0.0, 0.0);
        let d = vec3(0.0, 0.0, -1.0);
        let hit = plane.hit(e, d, 0.1, 100.0);
        assert!(hit.is_some());
        let hit = hit.unwrap();
        assert_eq!(hit.t, 4.0);
        assert_eq!(hit.p, vec3(0.0, 0.0, -4.0));
        assert_eq!(hit.n, vec3(0.0, 0.0, 1.0));
        assert_eq!(hit.material, plane.material);
    }
}