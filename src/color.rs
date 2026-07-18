use crate::interval::Interval;
use crate::vec3::Color;

pub fn write_color(pixel_color: Color) -> String {
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();

    let intensity = Interval::new(0.0, 0.999);
    let r = intensity.clamp(r) * 256.0;
    let g = intensity.clamp(g) * 256.0;
    let b = intensity.clamp(b) * 256.0;

    format!("{} {} {}", r as i32, g as i32, b as i32)
}
