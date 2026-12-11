mod camera;
mod rays;
mod film;
mod sphere;
mod plane;
mod render;
mod shape;
mod material;
mod mesh;
mod texture;
mod helper;

use glam::{Vec3, vec3};
use render::{Scene, Light};
use crate::camera::{Camera};
use crate::film::{Film};
use crate::material::{Material, Color};
use crate::sphere::Sphere;
use crate::shape::Shape;

fn main() {
    // Build scenes
    let sphere_scene = build_sphere_lineup();
    let mirror_scene = build_mirror_scene();

    let camera_distribution = make_camera(1.0, 16, 8);

    render_image(
        &camera_distribution,
        &sphere_scene,
        "spheres_distribution.png",
    );

    render_image(
        &camera_distribution,
        &mirror_scene,
        "mirrors_distribution.png",
    );

    println!("All four renders completed!");
}

// Helper functions to set up the scene

fn make_material(
    color: Color,
    reflective: bool,
    roughness: f32,
) -> Material {
    Material {
        diffuse: color,
        specular: Color {
            r: 1.0,
            g: 1.0,
            b: 1.0,
        },
        shininess: 100.0,
        fuzziness: false,
        reflective,
        roughness,
        texture: None,
    }
}

fn make_floor() -> Box<dyn Shape> {
    Box::new(plane::Plane {
        a: vec3(0.0, 0.0, 0.0),
        n: Vec3::Y,
        material: make_material(
            Color {
                r: 0.7,
                g: 0.7,
                b: 0.7,
            },
            false,
            0.0,
        ),
    })
}

fn make_sphere(
    position: Vec3,
    radius: f32,
    material: Material,
) -> Box<dyn Shape> {
    Box::new(Sphere {
        c: position,
        r: radius,
        material,
    })
}

fn build_sphere_lineup() -> Scene {
    let mut objects: Vec<Box<dyn Shape>> = Vec::new();

    objects.push(make_floor());

    let colors: Vec<Color> = vec![
        Color { r: 0.9, g: 0.3, b: 0.3 },
        Color { r: 0.9, g: 0.6, b: 0.3 },
        Color { r: 0.9, g: 0.9, b: 0.3 },
        Color { r: 0.3, g: 0.9, b: 0.3 },
        Color { r: 0.3, g: 0.9, b: 0.9 },
        Color { r: 0.3, g: 0.3, b: 0.9 },
    ];

    for spherenum in -1..5 {
        let sphere = Sphere { 
            c: vec3(spherenum as f32 * -3.0, 3.0, spherenum as f32 * 6.0), 
            r: 3.0, 
            material: Material { 
                diffuse: colors[(spherenum + 1) as usize], 
                specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
                shininess: 100.0, fuzziness: false, reflective: false, 
                roughness: 0.0, texture: None 
            } 
        };
        objects.push(Box::new(sphere));
    }

    let scene = Scene::new(objects, vec![
        Light { 
            position: vec3(8.0, 27.0, 12.0), 
            color: Color { r: 0.8, g: 0.75, b: 0.65 }, 
            u: Vec3::new(1.0, 0.0, 0.0),
            v: Vec3::new(0.0, 0.0, 1.0)
        }, //key light
        Light { 
            position: vec3(-6.0, 15.0, -14.0), 
            color: Color { r: 0.2, g: 0.3, b: 0.5 }, 
            u: Vec3::new(1.0, 0.0, 0.0), 
            v: Vec3::new(0.0, 0.0, 1.0) }, //fill light
    ]);
    scene
}

fn build_mirror_scene() -> Scene {
    let mut objects: Vec<Box<dyn Shape>> = Vec::new();

    objects.push(make_floor());

    // Perfect mirror
    objects.push(make_sphere(
        vec3(-4.0, 1.5, 3.0),
        1.5,
        make_material(
            Color { r: 1.0, g: 1.0, b: 1.0 },
            true,
            0.0,
        ),
    ));

    // Slightly glossy mirror
    objects.push(make_sphere(
        vec3(0.0, 1.5, 3.0),
        1.5,
        make_material(
            Color { r: 1.0, g: 1.0, b: 1.0 },
            true,
            0.15,
        ),
    ));

    // Rough glossy mirror
    objects.push(make_sphere(
        vec3(4.0, 1.5, 3.0),
        1.5,
        make_material(
            Color { r: 1.0, g: 1.0, b: 1.0 },
            true,
            0.4,
        ),
    ));

    // Colorful spheres to reflect
    objects.push(make_sphere(
        vec3(-7.0, 1.0, -2.0),
        1.0,
        make_material(
            Color { r: 0.9, g: 0.1, b: 0.1 },
            false,
            0.0,
        ),
    ));

    objects.push(make_sphere(
        vec3(0.0, 1.0, -3.0),
        1.0,
        make_material(
            Color { r: 0.1, g: 0.8, b: 0.2 },
            false,
            0.0,
        ),
    ));

    objects.push(make_sphere(
        vec3(7.0, 1.0, -2.0),
        1.0,
        make_material(
            Color { r: 0.1, g: 0.3, b: 0.95 },
            false,
            0.0,
        ),
    ));

    // Additional colored objects behind the mirrors
    objects.push(make_sphere(
        vec3(-7.0, 1.0, 9.0),
        1.0,
        make_material(
            Color { r: 0.9, g: 0.6, b: 0.1 },
            false,
            0.0,
        ),
    ));

    objects.push(make_sphere(
        vec3(7.0, 1.0, 9.0),
        1.0,
        make_material(
            Color { r: 0.6, g: 0.2, b: 0.9 },
            false,
            0.0,
        ),
    ));

    Scene::new(objects, vec![
        Light {
            position: vec3(8.0, 20.0, -2.0),
            color: Color { r: 0.9, g: 0.85, b: 0.8 },
            u: vec3(4.0, 0.0, 0.0),
            v: vec3(0.0, 0.0, 4.0),
        },
        Light {
            position: vec3(-8.0, 12.0, 8.0),
            color: Color { r: 0.3, g: 0.4, b: 0.7 },
            u: vec3(2.0, 0.0, 0.0),
            v: vec3(0.0, 0.0, 2.0),
        },
    ])
}

fn make_camera(defocus_angle: f32, samples_per_pixel: u32, shadow_samples: u32) -> Camera {
    let eye = vec3(0.0, 7.0, -18.0);
    let target = vec3(0.0, 1.5, 3.0);

    let focus_distance = (eye - target).length();

    Camera::new(
        eye,
        target,
        Vec3::Y,
        45.0,     // Field of view
        4.0 / 3.0,  // Aspect ratio
        3,       // Max ray depth
        samples_per_pixel,  // Samples per pixel
        defocus_angle,      // 0 = no DOF, 2.5 = DOF
        focus_distance,
        shadow_samples,      // Shadow samples
    )
}

fn render_image(
    camera: &Camera,
    scene: &Scene,
    filename: &str,
) {
    let mut film = Film::new(1024, 768);

    camera.render(scene, &mut film);

    film.save(filename);
}