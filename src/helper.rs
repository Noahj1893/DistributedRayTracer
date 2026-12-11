use glam::{Vec3};

fn random_double() -> f32 {
    rand::random::<f32>()
}

fn random_double_range(min: f32, max: f32) -> f32 {
    min + (max - min) * random_double()
}

fn random_vector_range(min: f32, max: f32) -> Vec3 {
    Vec3::new(random_double_range(min, max), random_double_range(min, max), random_double_range(min, max))
}

fn random_unit_vector() -> Vec3 {
    loop {
        let p = random_vector_range(-1.0, 1.0);
        let lensq = p.length_squared(); //fast bc doesnt use sqrt operation
        if 1e-160 < lensq && lensq <= 1.0 {
            return p / lensq.sqrt();
        }
    }
}
pub fn random_on_hemisphere(normal: &Vec3) -> Vec3 {
    let on_unit_sphere = random_unit_vector();
    if on_unit_sphere.dot(*normal) > 0.0 { // In the same hemisphere as the normal
        on_unit_sphere
    } else {
        -on_unit_sphere
    }
}

pub fn random_in_unit_disk() -> Vec3 {
    loop {
        let p = Vec3::new(random_double_range(-1.0, 1.0), random_double_range(-1.0, 1.0), 0.0);
        if p.length_squared() < 1.0 {
            return p;
        }
    }
}
pub fn reflect (v: Vec3 , n: Vec3) -> Vec3 {
    return v - 2.0 * v.dot(n) * n;
}

pub fn random_in_unit_sphere() -> Vec3 {
    loop {
        let p = Vec3::new(
            rand::random::<f32>() * 2.0 - 1.0,
            rand::random::<f32>() * 2.0 - 1.0,
            rand::random::<f32>() * 2.0 - 1.0,
        );

        if p.length_squared() < 1.0 {
            return p;
        }
    }
}