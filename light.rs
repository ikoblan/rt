use crate::color::Color;
use crate::vector::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct PointLight {
    pub position: Vec3,
    pub color: Color,
    pub brightness: f64,
}

impl PointLight {
    pub const fn new(position: Vec3, color: Color, brightness: f64) -> Self {
        Self {
            position,
            color,
            brightness,
        }
    }
}
