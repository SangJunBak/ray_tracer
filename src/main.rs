mod color;
mod ray;
mod vec3;

use color::write_color;
use vec3::Color;

use crate::ray::Ray;
use crate::vec3::{Point3, Vec3};

const IMAGE_WIDTH_PX: i32 = 400;

const IMAGE_RATIO: f32 = 9.0 / 16.0;

const IMAGE_HEIGHT_PX: i32 = (IMAGE_RATIO * (IMAGE_WIDTH_PX as f32)) as i32;

const CAM_VIEWPORT_HEIGHT_PX: f32 = 2.0;
const CAM_VIEWPORT_WIDTH_PX: f32 =
    CAM_VIEWPORT_HEIGHT_PX * ((IMAGE_WIDTH_PX as f32) / (IMAGE_HEIGHT_PX as f32));

const CAM_FOCAL_LENGTH: f64 = 1.0;

trait Hittable {
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, hit_record: &mut HitRecord) -> bool;
}

struct Sphere {
    center: Point3,
    radius: f64,
}

#[derive(Default)]
struct HitRecord {
    point: Point3,
    normal: Vec3,
    t: f64,
    front_face: bool,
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
    fn hit(&self, ray: &Ray, t_min: f64, t_max: f64, hit_record: &mut HitRecord) -> bool {
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(&ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;
        if discriminant < 0.0 {
            return false;
        }
        let sqrtd = discriminant.sqrt();
        let root = (-half_b - sqrtd) / a;
        if root < t_min || root > t_max {
            return false;
        }
        hit_record.t = root;
        hit_record.point = ray.at(root);
        let outward_normal = (hit_record.point - self.center) / self.radius;
        hit_record.set_face_normal(ray, outward_normal);
        return true;
    }
}

fn ray_color(ray: &Ray) -> Color {
    let sphere = Sphere {
        center: Point3::new(0.0, 0.0, -1.0),
        radius: 0.5,
    };
    let mut hit_record = HitRecord::default();
    if sphere.hit(ray, 0.0, f64::INFINITY, &mut hit_record) {
        return 0.5
            * Color::new(
                hit_record.normal.x() + 1.0,
                hit_record.normal.y() + 1.0,
                hit_record.normal.z() + 1.0,
            );
    }

    let unit_direction = ray.direction.unit_vector();
    let a = 0.5 * (unit_direction.y() + 1.0);
    (1.0 - a) * Color::new(1.0, 1.0, 1.0) + a * Color::new(0.5, 0.7, 1.0)
}

fn main() {
    // Camera
    let camera_origin = Point3::new(0.0, 0.0, 0.0);
    let viewport_u = Vec3::new(CAM_VIEWPORT_WIDTH_PX as f64, 0.0, 0.0);
    let viewport_v = Vec3::new(0.0, -CAM_VIEWPORT_HEIGHT_PX as f64, 0.0);

    let viewport_upper_left = camera_origin
        - Vec3::new(0.0, 0.0, CAM_FOCAL_LENGTH)
        - (viewport_u / 2.0)
        - (viewport_v / 2.0);
    let pixel_delta_u = viewport_u / (IMAGE_WIDTH_PX as f64);
    let pixel_delta_v = viewport_v / (IMAGE_HEIGHT_PX as f64);

    let pixel_00_loc = viewport_upper_left + 0.5 * (pixel_delta_u + pixel_delta_v);

    println!("P3");
    println!("{IMAGE_WIDTH_PX} {IMAGE_HEIGHT_PX}");
    println!("255");
    for j in 0..IMAGE_HEIGHT_PX {
        for i in 0..IMAGE_WIDTH_PX {
            let pixel_sample =
                pixel_00_loc + (i as f64 * pixel_delta_u) + (j as f64 * pixel_delta_v);

            let ray_direction = pixel_sample - camera_origin;

            let ray = Ray {
                origin: camera_origin,
                direction: ray_direction,
            };

            let pixel_color = ray_color(&ray);

            println!("{}", write_color(pixel_color));
        }
    }
}
