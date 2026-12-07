use glam::{Vec3};
use crate::shape::{Hit, Shape};
use crate::material::{Color};

pub struct Scene {
    pub objects: Vec<Box<dyn Shape>>,
    pub lights: Vec<Light>
}

pub struct Light {
    pub position: Vec3,
    pub color: Color
}

impl Scene {
    pub fn new(objects: Vec<Box<dyn Shape>>, lights: Vec<Light>) -> Self {
        Self { objects, lights }
    }
    pub fn add_object(&mut self, shapes: Box<dyn Shape>) {
        self.objects.push(shapes);
    }

    // return the hit point, normal, and material(color for now) of closest hit
    pub fn closest_hit(&self, e: Vec3, d: Vec3, t_min: f32, t_max: f32) -> Option<Hit> {
        let mut closest_t = t_max;
        let mut closest_hit = None;

        for object in &self.objects {
            if let Some(hit) = object.hit(e, d, t_min, closest_t) {
                closest_t = hit.t;
                closest_hit = Some(hit);
            }
        }
        
        closest_hit
    }
}