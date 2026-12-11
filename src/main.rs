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
    //front view
    let cam1 = Camera::new(
    vec3(0.0, 12.0, -10.0), // eye: where the camera sits
    vec3(0.0, 3.0, 0.0), // target: what it looks at
    Vec3::Y, 90.0, 4.0 / 3.0, 3, 16,
    5.0, 12.0, 4); 

    // view plane
    let mut film = Film::new(1024, 768);

    let mut objs:Vec<Box<dyn Shape>> = Vec::new();
    let colors: Vec<Color> = vec![
        Color { r: 0.9, g: 0.3, b: 0.3 },
        Color { r: 0.9, g: 0.6, b: 0.3 },
        Color { r: 0.9, g: 0.9, b: 0.3 },
        Color { r: 0.3, g: 0.9, b: 0.3 },
        Color { r: 0.3, g: 0.9, b: 0.9 },
        Color { r: 0.3, g: 0.3, b: 0.9 },
    ];
    
    let plane = plane::Plane { 
        a: vec3(0.0, 0.0, 0.0), 
        n: vec3(0.0, 0.9, 0.0), 
        material: Material { 
            diffuse: Color { r: 0.7, g: 0.7, b: 0.7 }, 
            specular: Color { r: 0.0, g: 0.0, b: 0.0 }, 
            shininess: 100.0, fuzziness: false, reflective: false, roughness: 0.0, texture: None 
        } 
    };
    objs.push(Box::new(plane));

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
        objs.push(Box::new(sphere));
    }

    let scene1 = Scene::new(objs, vec![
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

    let cam_soft_shadows = Camera::new(
    vec3(0.0, 12.0, -10.0), // eye: where the camera sits
    vec3(0.0, 3.0, 0.0), // target: what it looks at
    Vec3::Y, 90.0, 4.0 / 3.0, 3, 16,
    5.0, 12.0, 8);

    let mut film_soft_shadows = Film::new(1024, 768);

    let mut shadow_objs:Vec<Box<dyn Shape>> = Vec::new();
    
    let plane = plane::Plane { 
        a: vec3(0.0, 0.0, 0.0), 
        n: vec3(0.0, 0.9, 0.0), 
        material: Material { 
            diffuse: Color { r: 0.7, g: 0.7, b: 0.7 }, 
            specular: Color { r: 0.0, g: 0.0, b: 0.0 }, 
            shininess: 100.0, fuzziness: false, reflective: false, roughness: 0.0, texture: None 
        } 
    };
    shadow_objs.push(Box::new(plane));

    let center_sphere = Sphere { 
        c: vec3(0.0, 3.0, 0.0), 
        r: 3.0, 
        material: Material { 
            diffuse: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            shininess: 100.0, fuzziness: false, reflective: true, roughness: 0.0, texture: None 
        } 
    };
    let side_sphere = Sphere { 
        c: vec3(8.0, 3.0, 0.0), 
        r: 3.0, 
        material: Material { 
            diffuse: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            shininess: 100.0, fuzziness: false, reflective: true, roughness: 0.15, texture: None 
        } 
    };
    let side_sphere2 = Sphere { 
        c: vec3(-8.0, 3.0, 0.0), 
        r: 3.0, 
        material: Material { 
            diffuse: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            shininess: 100.0, fuzziness: false, reflective: true, roughness: 0.4, texture: None 
        } 
    };

    let side_sphere3 = Sphere { 
        c: vec3(0.0, 3.0, -8.0), 
        r: 3.0, 
        material: Material { 
            diffuse: Color { r: 1.0, g: 0.3, b: 0.3 }, 
            specular: Color { r: 1.0, g: 1.0, b: 1.0 }, 
            shininess: 100.0, fuzziness: false, reflective: false, roughness: 0.0, texture: None 
        } 
    };

    shadow_objs.push(Box::new(center_sphere));
    shadow_objs.push(Box::new(side_sphere));
    shadow_objs.push(Box::new(side_sphere2));
    shadow_objs.push(Box::new(side_sphere3));

    let shadow_scene = Scene::new(shadow_objs, vec![
        Light { 
            position: vec3(8.0, 27.0, 12.0), 
            color: Color { r: 0.8, g: 0.75, b: 0.65 }, 
            u: Vec3::new(4.0, 0.0, 0.0),
            v: Vec3::new(0.0, 0.0, 4.0)
        }, //key light
    ]);
    
    // render loop, fire camera ray through each pixel
    cam_soft_shadows.render(&shadow_scene, &mut film_soft_shadows);
    film_soft_shadows.save("mirror.png");
    //cam1.render(&scene1, &mut film);
    //film.save("spheres1.png");

}