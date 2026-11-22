mod camera;
mod color;
mod interval;
mod material;
mod ray;
mod util;
mod vec3;

use crate::camera::Camera;
use crate::interval::Interval;
use crate::material::Material;
use crate::ray::Ray;
use crate::vec3::{Color, Point3, Vec3};

use std::rc::Rc;

pub trait Hittable {
    fn hit(&self, ray: &Ray, ray_t: Interval, hit_record: &mut HitRecord) -> bool;
}

#[derive(Clone, Copy, Debug)]
struct Sphere {
    center: Point3,
    radius: f64,
    material: Material,
}

impl Sphere {
    fn new(center: Point3, radius: f64, material: Material) -> Self {
        Self {
            center,
            radius,
            material,
        }
    }
}

#[derive(Default, Clone, Copy, Debug)]
pub struct HitRecord {
    point: Point3,
    normal: Vec3,
    t: f64,
    front_face: bool,
    /// Material of the surface that was hit.
    material: Option<Material>,
}

impl HitRecord {
    fn set_face_normal(&mut self, ray: &Ray, outward_normal: Vec3) {
        self.front_face = ray.direction.dot(&outward_normal) < 0.0;
        self.normal = if self.front_face {
            outward_normal
        } else {
            -outward_normal
        };
    }
}

impl Hittable for Sphere {
    fn hit(&self, ray: &Ray, ray_t: Interval, hit_record: &mut HitRecord) -> bool {
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(&ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return false;
        }
        let sqrtd = discriminant.sqrt();

        // Find the nearest root that lies in the acceptable range.
        let mut root = (-half_b - sqrtd) / a;
        if !ray_t.surrounds(root) {
            root = (-half_b + sqrtd) / a;
            if !ray_t.surrounds(root) {
                return false;
            }
        }

        hit_record.t = root;
        hit_record.point = ray.at(root);
        let outward_normal = (hit_record.point - self.center) / self.radius;
        hit_record.set_face_normal(ray, outward_normal);
        hit_record.material = Some(self.material);
        true
    }
}

#[derive(Default)]
struct HittableList {
    objects: Vec<Rc<dyn Hittable>>,
}

impl HittableList {
    fn add(&mut self, object: Rc<dyn Hittable>) {
        self.objects.push(object);
    }

    fn clear(&mut self) {
        self.objects.clear();
    }
}

impl Hittable for HittableList {
    /// Returns true if the ray hits any object in the list, false otherwise.
    /// The hit record is updated with the closest hit record.
    fn hit(&self, ray: &Ray, ray_t: Interval, hit_record: &mut HitRecord) -> bool {
        let mut temp_record = HitRecord::default();

        let mut closest_so_far = ray_t.max;
        let mut has_hit = false;

        for object in &self.objects {
            if object.hit(
                ray,
                Interval::new(ray_t.min, closest_so_far),
                &mut temp_record,
            ) {
                *hit_record = temp_record;
                closest_so_far = hit_record.t;
                has_hit = true;
            }
        }

        has_hit
    }
}

fn main() {
    // World
    let mut world = HittableList::default();

    // Section 10.5 scene: matte ground and center sphere, metal spheres on each side.
    let material_ground = Material::Lambertian {
        albedo: Color::new(0.8, 0.8, 0.0),
    };
    let material_center = Material::Lambertian {
        albedo: Color::new(0.1, 0.2, 0.5),
    };
    let material_left = Material::Metal {
        albedo: Color::new(0.8, 0.8, 0.8),
    };
    let material_right = Material::Metal {
        albedo: Color::new(0.8, 0.6, 0.2),
    };

    world.add(Rc::new(Sphere::new(
        Point3::new(0.0, -100.5, -1.0),
        100.0,
        material_ground,
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new(0.0, 0.0, -1.2),
        0.5,
        material_center,
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new(-1.0, 0.0, -1.0),
        0.5,
        material_left,
    )));
    world.add(Rc::new(Sphere::new(
        Point3::new(1.0, 0.0, -1.0),
        0.5,
        material_right,
    )));

    // world.add(Rc::new(Sphere {
    //     center: Point3::new(1.2, 0.0, -1.0),
    //     radius: 0.5,
    // }));

    // world.add(Rc::new(Sphere {
    //     center: Point3::new(-40.0, 0.0, -3.0),
    //     radius: 0.05,
    // }));

    // world.add(Rc::new(Sphere {
    //     center: Point3::new(-40.0, 0.0, -2.0),
    //     radius: 0.025,
    // }));

    let mut camera = Camera::default();
    camera.aspect_ratio = 16.0 / 9.0;
    camera.image_width = 800;
    camera.max_collision_recursion_depth = 50;
    camera.render(&world);
}
