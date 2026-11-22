use crate::interval::Interval;
use crate::vec3::Color;

pub fn write_color(pixel_color: Color) -> String {
    // Most pictures actually view the color values
    // in gamma space since gamma space allows more
    // of the 256 range to dark colors. Thus we convert our colors
    // from linear space to gamma space.
    let linear_to_gamma = |linear_component: f64| {
        if linear_component > 0.0 {
            linear_component.sqrt()
        } else {
            0.0
        }
    };

    let r = linear_to_gamma(pixel_color.x());
    let g = linear_to_gamma(pixel_color.y());
    let b = linear_to_gamma(pixel_color.z());

    let intensity = Interval::new(0.0, 0.999);
    let r = intensity.clamp(r) * 256.0;
    let g = intensity.clamp(g) * 256.0;
    let b = intensity.clamp(b) * 256.0;

    format!("{} {} {}", r as i32, g as i32, b as i32)
}
