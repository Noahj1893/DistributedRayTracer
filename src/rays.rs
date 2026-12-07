use std::fmt;
use glam::{Mat4, Vec3};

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
    pub fn evaluate_point(&self, t: f32) -> Vec3 {
        let origin = self.get_origin();
        let direction = self.get_direction();
        Vec3::new(
            origin[0] + t * direction[0],
            origin[1] + t * direction[1],
            origin[2] + t * direction[2],
        )
    }
}
impl fmt::Display for Ray {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "Ray(origin: {:.1}, direction: {:.1})", self.origin, self.direction)
    }
}

fn transform_ray(ray: &Ray, matrix: Mat4) -> Ray {
    let origin = ray.get_origin();
    let direction = ray.get_direction();

    let transformed_origin = matrix.transform_point3(origin);

    let transformed_direction = matrix.transform_vector3(direction);

    Ray::new(transformed_origin, transformed_direction)
}

fn random_double() -> f32 {
    rand::random::<f32>()
}

fn random_double_range(min: f32, max: f32) -> f32 {
    min + (max - min) * random_double()
}

fn random_vector() -> Vec3 {
    Vec3::new(random_double(), random_double(), random_double())
}
fn random_vector_range(min: f32, max: f32) -> Vec3 {
    Vec3::new(random_double_range(min, max), random_double_range(min, max), random_double_range(min, max))
}

fn random(min: f32, max: f32) -> Vec3 {
    Vec3::new(random_double_range(min, max), random_double_range(min, max), random_double_range(min, max))
}

fn random_unit_vector() -> Vec3 {
    loop {
        let p = random_vector_range(-1.0, 1.0);
        let lensq = p.length_squared(); //fast bc doesnt use sqrt operation
        if (1e-160 < lensq && lensq <= 1.0) {
            return p / lensq.sqrt();
        }
    }
}
pub fn random_on_hemisphere(normal: &Vec3) -> Vec3 {
    let on_unit_sphere = random_unit_vector();
    if (on_unit_sphere.dot(*normal) > 0.0) { // In the same hemisphere as the normal
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
}