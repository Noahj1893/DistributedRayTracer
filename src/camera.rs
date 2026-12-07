use glam::{Vec2, Vec3};
use crate::rays::{Ray, random_on_hemisphere};
use crate::film::{Film};
use crate::render::Scene;
use crate::shape::{Hit};
use crate::material::Color;

const BACKGROUND_COLOR: Color = Color { r: 0.4, g: 0.4, b: 0.4 }; // grey
const AMBIENT_LIGHT: f32 = 0.1; // ambient light factor

pub struct Camera {
    origin: Vec3, // eye position in world space [x, y ,z]
    u: Vec3, // unit "right" vector
    v: Vec3, // unit "up" vector
    w: Vec3, // unit "backward" -- the camera looks down -w
    horizontal: Vec3, // horizontal span of the view plane
    vertical: Vec3, // vertical span of the view plane
    lower_left: Vec3, // lower-left corner of the view plane

    max_depth: u32, // maximum recursion depth for ray tracing
    samples_per_pixel: u32, // number of samples per pixel for anti-aliasing
    pixel_samples_scale: f32, // scale factor for averaging pixel samples
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3,
        vfov_deg: f32, aspect: f32, max_depth: u32, samples_per_pixel: u32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        //build viewport
        let viewport_h = 2.0 * h; // view-plane height at d = 1
        let viewport_w = aspect * viewport_h; // ...and its width

        // orthonormal basis (right-handed; the camera looks down -w)
        let w = (eye - target).normalize(); // backward
        let u = up.cross(w).normalize(); // right
        let v = w.cross(u); // true up (already unit)
            
        // horizontal and vertical spans of the view plane
        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;
        let lower_left = eye - horizontal * 0.5 - vertical * 0.5 - w;

        Self { origin: eye, u, v, w, horizontal, vertical, lower_left, max_depth, samples_per_pixel, pixel_samples_scale: 1.0 / samples_per_pixel as f32 }
    }
    // perspective ray: every ray leaves the eye
    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let pixel_sample = self.lower_left
            + (s * self.horizontal)
            + (t  * self.vertical);

        // leaves the eye
        Ray::new(self.origin, pixel_sample - self.origin)
    }

    pub fn render(&self, scene: &Scene, film: &mut Film) {
        for y in 0..film.get_height() {
            for x in 0..film.get_width() {
                let mut color = Color { r: 0.0, g: 0.0, b: 0.0 };
                for _ in 0..self.samples_per_pixel { 
                    let (s, t) = pixel_to_uv(x, y, film.get_width(), film.get_height());
                    let ray = self.ray(s, t);
                    // need to average them
                    color = color.add_color_unclamped(self.ray_color(&ray, self.max_depth, &scene));
                }                //store in film
                film.set_pixel(x, y, color * self.pixel_samples_scale);
            }
        }
    }
    pub fn ray_color(&self, ray: &Ray, max_depth: u32, scene: &Scene) -> Color {
        if(max_depth <= 0) {
            return Color { r: 0.0, g: 0.0, b: 0.0 }; // black
        }
        match scene.closest_hit(ray.get_origin(), ray.get_direction(), 0.1, f32::INFINITY) {
            Some(hit) => {
                if hit.material.fuzziness == false {
                    return self.shade_pixel(hit, scene);
                }
                let direction = random_on_hemisphere(&hit.n);
                return self.ray_color(&Ray::new(hit.p, direction), max_depth - 1, scene) * 0.5 + self.shade_pixel(hit, scene) * 0.5;
            },
            None => {
                return BACKGROUND_COLOR;
            }
        }
    }
    pub fn shade_pixel(&self, hit: Hit, scene: &Scene) -> Color {
        // Ambient term: L = ka * Ia
        let mut pixel_color = Color {
            r: hit.material.diffuse.r * AMBIENT_LIGHT,  
            g: hit.material.diffuse.g * AMBIENT_LIGHT, 
            b: hit.material.diffuse.b * AMBIENT_LIGHT
        };  
        
        //L = kd I max(0, n · l) + ks I max(0, n · h)p
        for light in &scene.lights {
            // Unit vector from hit point toward the light
            let l = (light.position - hit.p).normalize();
            let t_light = (light.position - hit.p).length();

            // shadow test: cast p + t l; any hit with ε < t < t_light -> skip light 
            match scene.closest_hit(hit.p, l, 0.001, t_light) {
                Some(_) => continue, // in shadow
                None => {} // not in shadow
            }
            
            // Diffuse term: kd * I * max(0, n · l)
            let diffuse_color = match &hit.material.texture {
                Some(texture) => {
                    // Get the UV coordinates on the sphere
                    let uv = hit.uv;

                    // Sample the texture
                    let texel = texture.sample_bilinear(uv);

                    Color {
                        r: texel.x,
                        g: texel.y,
                        b: texel.z,
                    }
                }
                None => hit.material.diffuse,
            };
            let diffuse = Color {
                r: (diffuse_color.r * light.color.r * hit.n.dot(l).max(0.0)),
                g: (diffuse_color.g * light.color.g * hit.n.dot(l).max(0.0)),
                b: (diffuse_color.b * light.color.b * hit.n.dot(l).max(0.0))
            };

            let v = (self.origin - hit.p).normalize(); // unit vector from hit point toward the camera
            let halfway = (v + l).normalize();

            let specular = Color {
                r: (hit.material.specular.r * light.color.r * hit.n.dot(halfway).max(0.0).powf(hit.material.shininess)),
                g: (hit.material.specular.g * light.color.g * hit.n.dot(halfway).max(0.0).powf(hit.material.shininess)),
                b: (hit.material.specular.b * light.color.b * hit.n.dot(halfway).max(0.0).powf(hit.material.shininess))
            };

            pixel_color = pixel_color + diffuse + specular;
        }
        pixel_color.clamp()
    }
}

pub fn pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    let offset = sample_square();

    let s = (x as f32 + 0.5 + offset.x) / width as f32;
    let t = 1.0 - (y as f32 + 0.5 + offset.y) / height as f32;
    (s, t)
}
pub fn sample_square() -> Vec2 {
    // returns a random point [-0.5, 0.5] x [-0.5, 0.5]
    let x = rand::random::<f32>() - 0.5;
    let y = rand::random::<f32>() - 0.5;
    Vec2::new(x, y)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    // test that the ray it shoots to the center is correct
    fn center_ray() {
        let camera = Camera::new(
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::new(0.0, 1.0, 0.0),
            90.0,
            1.0,
            5,
            10,
        );

        let ray = camera.ray(0.5, 0.5);

        assert!(ray.get_direction().normalize().abs_diff_eq(
            Vec3::new(0.0, 0.0, -1.0),
            0.0001
        ));
    }

    #[test]
    fn corner_rays() {
        // Camera like it's own coordinate system, looking down -z, +y up, +x right
        let camera = Camera::new(
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -1.0),
            Vec3::Y,
            90.0,
            1.0,
            5,
            10,
        );

        let bottom_left = camera.ray(0.0, 0.0);
        let bottom_right = camera.ray(1.0, 0.0);
        let top_left = camera.ray(0.0, 1.0);
        let top_right = camera.ray(1.0, 1.0);

        // each corner ray should point to a corner which is -+1, -+1
        assert!(bottom_left.get_direction().normalize().abs_diff_eq(
            Vec3::new(-1.0, -1.0, -1.0).normalize(),
            0.0001
        ));

        assert!(bottom_right.get_direction().normalize().abs_diff_eq(
            Vec3::new(1.0, -1.0, -1.0).normalize(),
            0.0001
        ));

        assert!(top_left.get_direction().normalize().abs_diff_eq(
            Vec3::new(-1.0, 1.0, -1.0).normalize(),
            0.0001
        ));

        assert!(top_right.get_direction().normalize().abs_diff_eq(
            Vec3::new(1.0, 1.0, -1.0).normalize(),
            0.0001
        ));
    }
}