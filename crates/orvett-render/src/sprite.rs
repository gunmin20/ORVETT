use crate::{Scene, Texture, TexturedQuad, Transform2D, Vec2};
use orvett_ecs::World;

/// Attach beside Transform2D. The anchor is measured from the top left before flipping.
#[derive(Clone, Debug)]
pub struct Sprite {
    pub texture: Texture,
    pub size: Vec2,
    pub tint: [f32; 4],
    pub visible: bool,
    pub flip_x: bool,
    pub flip_y: bool,
    pub anchor: Vec2,
    pub order: i32,
}
impl Sprite {
    /// One world unit per source pixel, centered on the entity.
    pub fn new(texture: Texture) -> Self {
        let [w, h] = texture.size();
        Self {
            texture,
            size: Vec2::new(w as f32, h as f32),
            tint: [1.; 4],
            visible: true,
            flip_x: false,
            flip_y: false,
            anchor: Vec2::splat(0.5),
            order: 0,
        }
    }
    fn quad(&self, mut transform: Transform2D, view: Option<(Vec2, Vec2)>) -> Option<TexturedQuad> {
        let size = self.size * transform.scale;
        let offset = (Vec2::splat(0.5) - self.anchor) * size * Vec2::new(1., -1.);
        let (sin, cos) = transform.rotation.sin_cos();
        transform.translation += Vec2::new(
            cos * offset.x - sin * offset.y,
            sin * offset.x + cos * offset.y,
        );
        if let Some((position, half)) = view {
            // A rotated quad's conservative axis-aligned extent includes negative scale.
            let h = size.abs() * 0.5;
            let extent = h * cos.abs() + Vec2::new(h.y, h.x) * sin.abs();
            if (transform.translation - position)
                .abs()
                .cmpgt(half + extent)
                .any()
            {
                return None;
            }
        }
        if self.flip_x {
            transform.scale.x *= -1.;
        }
        if self.flip_y {
            transform.scale.y *= -1.;
        }
        Some(TexturedQuad {
            texture: self.texture.clone(),
            size: self.size,
            tint: self.tint,
            transform,
        })
    }
}
#[derive(Clone, Copy, Debug, Default)]
pub struct RenderStats {
    pub visible_sprites: usize,
    pub culled_sprites: usize,
    pub draw_calls: usize,
    pub textures: usize,
}
impl Scene {
    /// Planned draw counts for the extracted list, sampled on demand.
    pub fn stats(&self) -> RenderStats {
        let mut stats = RenderStats {
            visible_sprites: self.sprites.len(),
            culled_sprites: self.culled,
            draw_calls: self.meshes.len(),
            textures: 0,
        };
        let mut textures = std::collections::HashSet::new();
        let mut last = None;
        for q in self.textured_draws() {
            let key = (q.texture.pixels().as_ptr(), q.texture.filter());
            textures.insert(key.0);
            if last != Some(key) {
                stats.draw_calls += 1;
                last = Some(key);
            }
        }
        stats.textures = textures.len();
        stats
    }
    pub(crate) fn extract_sprites(&mut self, world: &World, view: Option<(Vec2, Vec2)>) {
        self.sprites.clear();
        self.culled = 0;
        for (e, s, t) in world.query_pair::<Sprite, Transform2D>() {
            if !s.visible {
                continue;
            }
            if let Some(q) = s.quad(*t, view) {
                self.sprites.push((s.order, e, q));
            } else {
                self.culled += 1;
            }
        }
        self.sprites
            .sort_unstable_by_key(|(order, e, _)| (*order, *e));
    }
    /// Explicit quads draw first, then visible ECS sprites in layer and entity order.
    pub fn textured_draws(&self) -> impl Iterator<Item = &TexturedQuad> {
        self.quads
            .iter()
            .chain(self.sprites.iter().map(|(_, _, q)| q))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn anchor_order_visibility_and_despawn() {
        let mut world = World::default();
        let tex = Texture::rgba(2, 1, vec![255; 8]).unwrap();
        let mut scene = Scene::clear([0.; 3]);
        for order in [8, -2, 8] {
            let e = world.spawn();
            let mut sprite = Sprite::new(tex.clone());
            sprite.order = order;
            sprite.anchor = Vec2::ZERO;
            sprite.flip_y = true;
            world.insert(e, sprite).unwrap();
            world.insert(e, Transform2D::default()).unwrap();
        }
        scene.extract(&world);
        assert_eq!(scene.sprites[0].0, -2);
        assert!(scene.sprites[1].1 < scene.sprites[2].1);
        let first = &scene.sprites[0].2;
        assert_eq!(first.transform.translation, Vec2::new(1., -0.5));
        assert_eq!(first.transform.scale.y, -1.);
        assert!(first.texture.shares_pixels(&tex));
        world.get_mut::<Sprite>(scene.sprites[0].1).unwrap().visible = false;
        assert!(world.despawn(scene.sprites[1].1));
        scene.extract(&world);
        assert_eq!(scene.textured_draws().count(), 1);
    }
}
