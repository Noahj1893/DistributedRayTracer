use glam::{Vec3, Vec2};
use crate::shape::{Shape, Hit};
use crate::material::Material;


pub struct Sphere {
    pub c: Vec3, // center
    pub r: f32, // radius
    pub material: Material
}

impl Sphere {
    fn uv_at(&self, p: Vec3) -> Vec2 {
        let p = (p - self.c) / self.r; // unit vector from center to hit point
        let u = 0.5 + (p.z.atan2(p.x) / (2.0 * std::f32::consts::PI));
        let v = 0.5 - (p.y.asin() / std::f32::consts::PI);
        Vec2::new(u, v)
    }
}

impl Shape for Sphere { // center c, radius r
    fn hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let ec = e - self.c; // calculate bc used multiple times
        let a = d.dot(d); 
        let b = 2.0 * d.dot(ec); 
        let c = ec.dot(ec) - self.r * self.r;
        
        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 { return None; } // the ray misses if disc is negative
        let sq = discriminant.sqrt();

        let mut t = (-b - sq) / (2.0 * a); // near root first
        if t < t_min || t > t_max {
            t = (-b + sq) / (2.0 * a); // else the far root
            if t < t_min || t > t_max { return None; }
        }
        let p = e + t * d;
        let uv = self.uv_at(p);
        Some(Hit { t, p, n: (p - self.c) / self.r, material: self.material.clone(), uv })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glam::vec3;
    use crate::material::Color;

    #[test]
    fn test_hit() {
        let sphere = Sphere { c: vec3(0.0, 0.0, -5.0), r: 1.0, 
            material: Material { 
                diffuse: Color { r: 1.0, g: 0.0, b: 0.0 }, 
                specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
                shininess: 32.0, fuzziness: false, reflective: false, roughness: 0.0, texture: None 
            } 
        };
        let e = vec3(0.0, 0.0, 0.0);
        let d = vec3(0.0, 0.0, -1.0);
        let hit = sphere.hit(e, d, 0.1, 100.0);
        assert!(hit.is_some());
        let hit = hit.unwrap();
        assert_eq!(hit.t, 4.0);
        assert_eq!(hit.p, vec3(0.0, 0.0, -4.0));
        assert_eq!(hit.n, vec3(0.0, 0.0, 1.0));
        assert_eq!(hit.material, sphere.material);
    }
}