use glam::{Vec2, Vec3};
use crate::rays::{Ray};
use crate::helper::{random_on_hemisphere, random_in_unit_disk, reflect, random_in_unit_sphere};
use crate::film::{Film};
use crate::render::Scene;
use crate::shape::{Hit};
use crate::material::Color;

const BACKGROUND_COLOR: Color = Color { r: 0.4, g: 0.4, b: 0.4 }; // grey
const AMBIENT_LIGHT: f32 = 0.1; // ambient light factor

pub struct Camera {
    origin: Vec3,      // eye position in world space [x, y ,z]
    horizontal: Vec3,  // horizontal span of the view plane
    vertical: Vec3,    // vertical span of the view plane
    lower_left: Vec3,  // lower-left corner of the view plane

    max_depth: u32,             // maximum recursion depth for ray tracing
    samples_per_pixel: u32,     // number of samples per pixel for anti-aliasing
    pixel_samples_scale: f32,   // scale factor for averaging pixel samples

    defocus_angle: f32,         // Variation angle of rays through each pixel
    defocus_disk_u: Vec3,       // Defocus disk horizontal radius
    defocus_disk_v: Vec3,       // Defocus disk vertical radius

    shadow_samples: u32,        // number of samples for soft shadows
}

impl Camera {
    pub fn new(eye: Vec3, target: Vec3, up: Vec3, vfov_deg: f32, aspect: f32, max_depth: u32, 
        samples_per_pixel: u32, defocus_angle: f32, focus_distance: f32, shadow_samples: u32) -> Self {
        let theta = vfov_deg.to_radians();
        let h = (theta * 0.5).tan();
        //build viewport
        let viewport_h = 2.0 * h * focus_distance; // view-plane height at d = 1
        let viewport_w = aspect * viewport_h; //and width

        // orthonormal basis (right-handed; the camera looks down -w)
        let w = (eye - target).normalize(); // backward
        let u = up.cross(w).normalize(); // right
        let v = w.cross(u); // true up (already unit)
            
        // horizontal and vertical spans of the view plane
        let horizontal = viewport_w * u;
        let vertical = viewport_h * v;
        let lower_left = eye - (focus_distance * w) - horizontal * 0.5 - vertical * 0.5;

        let defocus_radius = focus_distance * (defocus_angle / 2.0).to_radians().tan();
        let defocus_disk_u = u * defocus_radius;
        let defocus_disk_v = v * defocus_radius;

        Self { origin: eye, horizontal, vertical, lower_left, max_depth,
             samples_per_pixel, pixel_samples_scale: 1.0 / samples_per_pixel as f32, defocus_angle, defocus_disk_u, defocus_disk_v, shadow_samples }
    }
    // perspective ray: every ray leaves the eye
    pub fn ray(&self, s: f32, t: f32) -> Ray {
        let pixel_sample = self.lower_left
            + (s * self.horizontal)
            + (t  * self.vertical);
        
        let ray_origin: Vec3;
        if self.defocus_angle <= 0.0 {    
            ray_origin = self.origin;
        } else {
            ray_origin = self.defocus_disk_sample();
        }

        // leaves the eye
        Ray::new(ray_origin, pixel_sample - ray_origin)
    }

    pub fn render(&self, scene: &Scene, film: &mut Film) {
        for y in 0..film.get_height() {
            for x in 0..film.get_width() {
                let mut color = Color { r: 0.0, g: 0.0, b: 0.0 };
                for _ in 0..self.samples_per_pixel {
                    let (s, t) = if self.samples_per_pixel == 1 {
                        no_offset_pixel_to_uv(
                            x, y, film.get_width(), film.get_height()
                        )
                    } else {
                        pixel_to_uv(
                            x, y, film.get_width(), film.get_height()
                        )
                    };
                    let ray = self.ray(s, t);
                    // need to average them
                    color = color.add_color_unclamped(self.ray_color(&ray, self.max_depth, &scene));
                }                //store in film
                film.set_pixel(x, y, color * self.pixel_samples_scale);
            }
        }
    }
    pub fn ray_color(&self, ray: &Ray, max_depth: u32, scene: &Scene) -> Color {
        if max_depth <= 0 {
            return Color { r: 0.0, g: 0.0, b: 0.0 }; // black
        }
        match scene.closest_hit(ray.get_origin(), ray.get_direction(), 0.001, f32::INFINITY) {
            Some(hit) => {
                if hit.material.reflective {
                    let incoming = ray.get_direction().normalize();

                    // Calculate ideal reflection
                    let reflected = reflect(incoming, hit.n).normalize();

                    // Perturb reflection based on roughness
                    let direction = if hit.material.roughness > 0.0 {
                        let perturbed = (
                            reflected +
                            hit.material.roughness * random_in_unit_sphere()
                        ).normalize();

                        // Prevent reflection rays from going below the surface
                        if perturbed.dot(hit.n) > 0.0 {
                            perturbed
                        } else {
                            reflected
                        }
                    } else {
                        reflected
                    };

                    // Trace reflected ray
                    let bounce = Ray::new(
                        hit.p + direction * 0.001,
                        direction,
                    );

                    let reflected_color =
                        self.ray_color(&bounce, max_depth - 1, scene);

                    // Apply material color (reflectance / attenuation)
                    return hit.material.diffuse * reflected_color;
                }

                if hit.material.fuzziness {
                    let direction = random_on_hemisphere(&hit.n);

                    return self.ray_color(
                        &Ray::new(hit.p, direction),
                        max_depth - 1,
                        scene,
                    ) * 0.5 + self.shade_pixel(hit, scene) * 0.5;
                }

                return self.shade_pixel(hit, scene);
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

        let v = (self.origin - hit.p).normalize(); // unit vector from hit point toward the camera

        //L = kd I max(0, n · l) + ks I max(0, n · h)p
        for light in &scene.lights {
            let mut current_light_value = Color { r: 0.0, g: 0.0, b: 0.0 };
            
            for i in 0..self.shadow_samples {
                for j in 0..self.shadow_samples {
                    let u = (i as f32 + 0.5) / self.shadow_samples as f32 * 2.0 - 1.0;
                    let v_sample = (j as f32 + 0.5) / self.shadow_samples as f32 * 2.0 - 1.0;

                    let sample_position = light.position + u * light.u + v_sample * light.v;
                    let direction = sample_position - hit.p;
                    let t_light = direction.length();
                    let l = direction.normalize();
                    match scene.closest_hit(hit.p, l, 0.001, t_light) {
                        Some(_) => continue, // in shadow
                        None => {} // not in shadow
                    }
                    let diffuse = Color {
                        r: (diffuse_color.r * light.color.r * hit.n.dot(l).max(0.0)),
                        g: (diffuse_color.g * light.color.g * hit.n.dot(l).max(0.0)),
                        b: (diffuse_color.b * light.color.b * hit.n.dot(l).max(0.0))
                    };

                    let halfway = (v + l).normalize();

                    let specular = Color {
                        r: (hit.material.specular.r * light.color.r * hit.n.dot(halfway).max(0.0).powf(hit.material.shininess)),
                        g: (hit.material.specular.g * light.color.g * hit.n.dot(halfway).max(0.0).powf(hit.material.shininess)),
                        b: (hit.material.specular.b * light.color.b * hit.n.dot(halfway).max(0.0).powf(hit.material.shininess))
                    };
                    current_light_value = current_light_value.add_color_unclamped(diffuse);
                    current_light_value = current_light_value.add_color_unclamped(specular);
                }   
            }
            let scale = 1.0 / (self.shadow_samples * self.shadow_samples) as f32;

            pixel_color = pixel_color + Color {
                r: current_light_value.r * scale,
                g: current_light_value.g * scale,
                b: current_light_value.b * scale,
            };
        }
        pixel_color.clamp()
    }
    fn defocus_disk_sample(&self) -> Vec3 {
        // Returns a random point in the camera defocus disk.
        let p = random_in_unit_disk();
        self.origin + (p[0] * self.defocus_disk_u) + (p[1] * self.defocus_disk_v)
    }
}
pub fn no_offset_pixel_to_uv(x: u32, y: u32, width: u32, height: u32) -> (f32, f32) {
    let s = (x as f32 + 0.5) / width as f32;
    let t = 1.0 - (y as f32 + 0.5) / height as f32;
    (s, t)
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
            10.0,
            1.0,
            4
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
            10.0,
            1.0,
            4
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