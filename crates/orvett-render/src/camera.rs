use glam::{Mat4, Vec2, Vec3};

/// World units, counterclockwise radians and local axis scale.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Transform2D {
    pub translation: Vec2,
    pub rotation: f32,
    pub scale: Vec2,
}
impl Default for Transform2D {
    fn default() -> Self {
        Self {
            translation: Vec2::ZERO,
            rotation: 0.,
            scale: Vec2::ONE,
        }
    }
}
impl Transform2D {
    pub fn matrix(self) -> Mat4 {
        Mat4::from_translation(self.translation.extend(0.))
            * Mat4::from_rotation_z(self.rotation)
            * Mat4::from_scale(self.scale.extend(1.))
    }
    pub fn local_to_world(self, point: Vec2) -> Vec2 {
        self.matrix().transform_point3(point.extend(0.)).truncate()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CameraError;
impl std::fmt::Display for CameraError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("camera requires a positive finite zoom, nonzero viewport and representable coordinates")
    }
}
impl std::error::Error for CameraError {}

/// At zoom one the viewport spans 540 world units vertically.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Camera2D {
    pub position: Vec2,
    zoom: f32,
}
impl Default for Camera2D {
    fn default() -> Self {
        Self {
            position: Vec2::ZERO,
            zoom: 1.,
        }
    }
}
impl Camera2D {
    pub fn zoom(self) -> f32 {
        self.zoom
    }
    pub fn set_zoom(&mut self, zoom: f32) -> Result<(), CameraError> {
        if !zoom.is_finite() || zoom <= 0. || !(540. / zoom).is_finite() {
            return Err(CameraError);
        }
        self.zoom = zoom;
        Ok(())
    }
    pub fn view(self) -> Mat4 {
        Mat4::from_translation(-self.position.extend(0.))
    }
    pub fn projection(self, [w, h]: [u32; 2]) -> Result<Mat4, CameraError> {
        if w == 0 || h == 0 || !self.position.is_finite() {
            return Err(CameraError);
        }
        let sy = self.zoom / 270.;
        let sx = sy * (h as f32 / w as f32);
        let scale = Vec2::new(sx, sy);
        if !scale.is_finite() || !scale.recip().is_finite() || !(scale * self.position).is_finite()
        {
            return Err(CameraError);
        }
        Ok(Mat4::from_scale(Vec3::new(sx, sy, 1.)))
    }
    pub fn world_to_screen(self, p: Vec2, size: [u32; 2]) -> Result<Vec2, CameraError> {
        let ndc = (self.projection(size)? * self.view()).transform_point3(p.extend(0.));
        let screen =
            Vec2::new(1. + ndc.x, 1. - ndc.y) * 0.5 * Vec2::new(size[0] as f32, size[1] as f32);
        screen.is_finite().then_some(screen).ok_or(CameraError)
    }
    pub fn screen_to_world(self, p: Vec2, size: [u32; 2]) -> Result<Vec2, CameraError> {
        let m = self.projection(size)?;
        let ndc = Vec2::new(
            2. * p.x / size[0] as f32 - 1.,
            1. - 2. * p.y / size[1] as f32,
        );
        let world = self.position + ndc / Vec2::new(m.x_axis.x, m.y_axis.y);
        world.is_finite().then_some(world).ok_or(CameraError)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compose_local_axes_before_translation() {
        let t = Transform2D {
            translation: Vec2::new(5., 4.),
            rotation: std::f32::consts::FRAC_PI_2,
            scale: Vec2::new(2., 3.),
        };
        assert!(
            t.local_to_world(Vec2::ONE)
                .abs_diff_eq(Vec2::new(2., 6.), 0.0001)
        );
    }
    #[test]
    fn invert_and_reject_bad_inputs() {
        let mut camera = Camera2D {
            position: Vec2::new(43., -12.),
            ..Default::default()
        };
        camera.set_zoom(2.).unwrap();
        for size in [[960, 540], [640, 480], [1024, 1024], [3440, 1440]] {
            let p = Vec2::new(75., 22.);
            let s = camera.world_to_screen(p, size).unwrap();
            assert!(s.y < size[1] as f32 * 0.5);
            assert!(
                camera
                    .screen_to_world(s, size)
                    .unwrap()
                    .abs_diff_eq(p, 0.0001)
            );
        }
        for z in [0., -1., f32::NAN, f32::INFINITY] {
            assert!(camera.set_zoom(z).is_err());
        }
        assert_eq!(camera.zoom(), 2.);
        assert!(camera.projection([0, 10]).is_err());
        assert!(camera.projection([10, 0]).is_err());
    }

    #[test]
    fn reject_unrepresentable_coordinates() {
        let mut c = Camera2D::default();
        let size = [3440, 1440];
        assert!(c.world_to_screen(Vec2::NAN, size).is_err());
        assert!(c.screen_to_world(Vec2::INFINITY, size).is_err());
        // Vertical extent fits f32, but half of the ultrawide horizontal extent overflows.
        c.set_zoom(1.7e-36).unwrap();
        assert!(c.screen_to_world(Vec2::ZERO, size).is_err());
        c.set_zoom(540.).unwrap();
        c.position.y = f32::MAX;
        assert!(c.projection(size).is_err());
    }
}
