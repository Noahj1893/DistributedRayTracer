use std::fmt;
use glam::{Vec3};

pub struct Ray {
    origin: Vec3,
    direction: Vec3
}
// Ray constructor
impl Ray {
    pub fn new(origin: Vec3, direction: Vec3) -> Ray {
        Ray { origin, direction }
    }
    pub fn get_origin(&self) -> Vec3 {
        self.origin
    }
    pub fn get_direction(&self) -> Vec3 {
        self.direction
    }
}
impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Ray(origin: {:.1}, direction: {:.1})", self.origin, self.direction)
    }
}