use crate::camera::Camera;
use crate::color::Color;
use crate::light::PointLight;
use crate::ray::Ray;
use crate::shape::{Cube, Cylinder, Plane, Shape, Sphere, T_MIN};
use crate::vector::Vec3;

pub struct Scene {
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    pub ambient: f64,
    pub background: Color,
}

impl Scene {
    pub fn preset(number: usize, width: usize, height: usize) -> (Self, Camera) {
        let (eye, target) = if number == 4 {
            (Vec3::new(6.0, 3.0, 5.0), Vec3::new(0.0, 0.8, 0.0))
        } else {
            (Vec3::new(4.0, 3.0, 7.0), Vec3::new(0.0, 0.8, 0.0))
        };
        let camera = Camera::look_at(
            eye,
            target,
            Vec3::new(0.0, 1.0, 0.0),
            45.0,
            width as f64 / height as f64,
        );
        let mut scene = Self {
            shapes: Vec::new(),
            lights: vec![PointLight::new(
                Vec3::new(-3.0, 7.0, 4.0),
                Color::WHITE,
                if number == 2 { 0.7 } else { 1.3 },
            )],
            ambient: if number == 2 { 0.12 } else { 0.18 },
            background: Color::new(0.08, 0.12, 0.18),
        };

        let sphere = Sphere {
            center: Vec3::new(-1.1, 0.9, 0.0),
            radius: 0.9,
            color: Color::new(0.85, 0.16, 0.12),
        };
        let cube = Cube {
            center: Vec3::new(1.0, 0.75, 0.0),
            half_size: Vec3::new(0.75, 0.75, 0.75),
            rotation_y: 0.35,
            color: Color::new(0.12, 0.32, 0.85),
        };
        let cylinder = Cylinder {
            center: Vec3::new(0.0, 0.7, -1.8),
            radius: 0.55,
            height: 1.4,
            rotation_y: 0.2,
            color: Color::new(0.15, 0.7, 0.3),
        };
        let plane = Plane {
            point: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 1.0, 0.0),
            color: Color::new(0.72, 0.72, 0.68),
        };

        match number {
            1 => scene.shapes.push(Box::new(Sphere {
                center: Vec3::new(0.0, 0.0, 0.0),
                radius: 1.0,
                color: sphere.color,
            })),
            2 => {
                scene.shapes.push(Box::new(plane));
                scene.shapes.push(Box::new(cube));
            }
            3 | 4 => {
                scene.shapes.push(Box::new(plane));
                scene.shapes.push(Box::new(cube));
                scene.shapes.push(Box::new(sphere));
                scene.shapes.push(Box::new(cylinder));
            }
            _ => unreachable!("validated scene number"),
        }
        (scene, camera)
    }

    fn closest_hit(&self, ray: &Ray, t_min: f64, t_max: f64) -> Option<crate::ray::HitRecord> {
        let mut closest = t_max;
        let mut result = None;
        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, t_min, closest) {
                closest = hit.t;
                result = Some(hit);
            }
        }
        result
    }

    pub fn trace(&self, ray: &Ray) -> Color {
        let Some(hit) = self.closest_hit(ray, T_MIN, f64::INFINITY) else {
            return self.background;
        };
        let mut illumination = Color::WHITE * self.ambient;
        for light in &self.lights {
            let to_light = light.position - hit.point;
            let distance = to_light.length();
            let light_direction = to_light / distance;
            let shadow_ray = Ray::new(hit.point + T_MIN * hit.normal, light_direction);
            if self
                .closest_hit(&shadow_ray, T_MIN, distance - T_MIN)
                .is_some()
            {
                continue;
            }
            let diffuse = hit.normal.dot(light_direction).max(0.0) * light.brightness;
            illumination = illumination + light.color * diffuse;
        }
        hit.color * illumination
    }
}

pub fn render(scene: &Scene, camera: &Camera, width: usize, height: usize) -> String {
    let mut output = format!("P3\n{width} {height}\n255\n");
    for y in 0..height {
        for x in 0..width {
            let color = scene
                .trace(&camera.ray_for_pixel(x, y, width, height))
                .to_rgb8();
            output.push_str(&format!("{} {} {}\n", color[0], color[1], color[2]));
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::{render, Scene};

    #[test]
    fn preset_scenes_contain_the_required_objects() {
        for (scene_number, expected_shapes) in [(1, 1), (2, 2), (3, 4), (4, 4)] {
            let (scene, _) = Scene::preset(scene_number, 4, 3);
            assert_eq!(scene.shapes.len(), expected_shapes);
        }
    }

    #[test]
    fn alternate_scene_uses_a_different_camera() {
        let (_, default_camera) = Scene::preset(3, 4, 3);
        let (_, alternate_camera) = Scene::preset(4, 4, 3);
        let default_ray = default_camera.ray_for_pixel(0, 0, 4, 3);
        let alternate_ray = alternate_camera.ray_for_pixel(0, 0, 4, 3);
        assert_ne!(default_ray.origin, alternate_ray.origin);
        assert_ne!(default_ray.direction, alternate_ray.direction);
    }

    #[test]
    fn plane_and_cube_scene_has_lower_brightness_than_sphere_scene() {
        let (sphere_scene, _) = Scene::preset(1, 4, 3);
        let (plane_and_cube_scene, _) = Scene::preset(2, 4, 3);
        assert!(plane_and_cube_scene.lights[0].brightness < sphere_scene.lights[0].brightness);
        assert!(plane_and_cube_scene.ambient < sphere_scene.ambient);
    }

    #[test]
    fn render_emits_a_valid_p3_header_and_raster() {
        let (scene, camera) = Scene::preset(1, 2, 2);
        let image = render(&scene, &camera, 2, 2);
        let mut lines = image.lines();
        assert_eq!(lines.next(), Some("P3"));
        assert_eq!(lines.next(), Some("2 2"));
        assert_eq!(lines.next(), Some("255"));
        assert_eq!(lines.count(), 4);
    }
}
