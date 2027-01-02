use super::{Gpu, RenderError};
use crate::texture::TextureKey;
use crate::{Filter, Mat4, Texture as Image, TexturedQuad};
use std::{cell::Cell, ops::Range};
use wgpu::{
    util::{BufferInitDescriptor, DeviceExt},
    *,
};

struct Binding {
    image: TextureKey,
    view: TextureView,
    group: BindGroup,
}

pub(super) struct Quads {
    pipeline: RenderPipeline,
    camera: Buffer,
    previous: Cell<Option<Mat4>>,
    group: BindGroup,
    unit: Buffer,
    instances: Buffer,
    dirty: Vec<Range<usize>>,
    staging: Vec<[f32; 14]>,
    bindings: Vec<Binding>,
    #[cfg(test)]
    uploads: usize,
    batches: Vec<(usize, Range<u32>)>,
}
impl Quads {
    pub(super) fn new(device: &Device, format: TextureFormat) -> Result<Self, RenderError> {
        let pipeline = Gpu::create_pipeline(
            device,
            format,
            include_str!("quad.wgsl"),
            &[
                VertexBufferLayout {
                    array_stride: 16,
                    step_mode: VertexStepMode::Vertex,
                    attributes: &vertex_attr_array![0=>Float32x2,1=>Float32x2],
                },
                VertexBufferLayout {
                    array_stride: 56,
                    step_mode: VertexStepMode::Instance,
                    attributes: &vertex_attr_array![2=>Float32x4,3=>Float32x2,4=>Float32x4,5=>Float32x4],
                },
            ],
            Some(BlendState::ALPHA_BLENDING),
        )?;
        let camera = device.create_buffer(&BufferDescriptor {
            label: Some("quad camera"),
            size: 64,
            usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[BindGroupEntry {
                binding: 0,
                resource: camera.as_entire_binding(),
            }],
        });
        let vertices: [[f32; 4]; 6] = [
            [-0.5, 0.5, 0., 0.],
            [0.5, 0.5, 1., 0.],
            [0.5, -0.5, 1., 1.],
            [-0.5, 0.5, 0., 0.],
            [0.5, -0.5, 1., 1.],
            [-0.5, -0.5, 0., 1.],
        ];
        let unit = device.create_buffer_init(&BufferInitDescriptor {
            label: Some("quad XY UV"),
            contents: bytemuck::cast_slice(&vertices),
            usage: BufferUsages::VERTEX,
        });
        Ok(Self {
            pipeline,
            camera,
            previous: Cell::new(None),
            group,
            unit,
            instances: Self::buffer(device, 56),
            dirty: Vec::new(),
            staging: Vec::new(),
            bindings: Vec::new(),
            #[cfg(test)]
            uploads: 0,
            batches: Vec::new(),
        })
    }
    fn buffer(device: &Device, size: u64) -> Buffer {
        device.create_buffer(&BufferDescriptor {
            label: Some("quad instances"),
            size,
            usage: BufferUsages::VERTEX | BufferUsages::COPY_DST,
            mapped_at_creation: false,
        })
    }
    fn binding(
        &mut self,
        device: &Device,
        queue: &Queue,
        image: &Image,
    ) -> Result<usize, RenderError> {
        if let Some(id) = self.bindings.iter().position(|b| b.image.matches(image)) {
            return Ok(id);
        }
        let view = if let Some(b) = self.bindings.iter().find(|b| b.image.same_image(image)) {
            b.view.clone()
        } else {
            let [width, height] = image.image_size();
            if width.max(height) > device.limits().max_texture_dimension_2d {
                return Err(RenderError("texture exceeds device dimensions".into()));
            }
            let size = Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            };
            let texture = device.create_texture(&TextureDescriptor {
                label: Some("quad sRGB"),
                size,
                mip_level_count: 1,
                sample_count: 1,
                dimension: TextureDimension::D2,
                format: TextureFormat::Rgba8UnormSrgb,
                usage: TextureUsages::TEXTURE_BINDING | TextureUsages::COPY_DST,
                view_formats: &[],
            });
            queue.write_texture(
                texture.as_image_copy(),
                image.pixels(),
                TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width * 4),
                    rows_per_image: None,
                },
                size,
            );
            #[cfg(test)]
            {
                self.uploads += 1;
            }
            texture.create_view(&Default::default())
        };
        let filter = match image.filter() {
            Filter::Nearest => FilterMode::Nearest,
            Filter::Linear => FilterMode::Linear,
        };
        let sampler = device.create_sampler(&SamplerDescriptor {
            mag_filter: filter,
            min_filter: filter,
            ..Default::default()
        });
        let group = device.create_bind_group(&BindGroupDescriptor {
            label: None,
            layout: &self.pipeline.get_bind_group_layout(1),
            entries: &[
                BindGroupEntry {
                    binding: 0,
                    resource: BindingResource::TextureView(&view),
                },
                BindGroupEntry {
                    binding: 1,
                    resource: BindingResource::Sampler(&sampler),
                },
            ],
        });
        self.bindings.push(Binding {
            image: TextureKey::new(image),
            view,
            group,
        });
        Ok(self.bindings.len() - 1)
    }
    pub(super) fn sync<'a>(
        &mut self,
        device: &Device,
        queue: &Queue,
        quads: impl Iterator<Item = &'a TexturedQuad>,
    ) -> Result<(), RenderError> {
        self.bindings.retain(|b| b.image.live());
        self.dirty.clear();
        let mut count = 0;
        self.batches.clear();
        for q in quads {
            let id = if let Some(&(last, _)) = self.batches.last()
                && self.bindings[last].image.matches(&q.texture)
            {
                last
            } else {
                self.binding(device, queue, &q.texture)?
            };
            let (s, c) = q.transform.rotation.sin_cos();
            let extent = q.size * q.transform.scale;
            let t = q.transform.translation;
            let [r, g, b, a] = q.tint;
            let n = count as u32;
            let [u, v, right, bottom] = q.texture.uv_rect();
            let instance = [
                extent.x * c,
                extent.x * s,
                -extent.y * s,
                extent.y * c,
                t.x,
                t.y,
                r,
                g,
                b,
                a,
                u,
                v,
                right,
                bottom,
            ];
            if self.staging.get(count) != Some(&instance) {
                if let Some(last) = self.dirty.last_mut()
                    && last.end == count
                {
                    last.end += 1;
                } else {
                    self.dirty.push(count..count + 1);
                }
                if count == self.staging.len() {
                    self.staging.push(instance);
                } else {
                    self.staging[count] = instance;
                }
            }
            count += 1;
            if let Some((prev, range)) = self.batches.last_mut()
                && *prev == id
            {
                range.end += 1;
            } else {
                self.batches.push((id, n..n + 1));
            }
        }
        self.staging.truncate(count);
        let len = std::mem::size_of_val(self.staging.as_slice()) as u64;
        if len > device.limits().max_buffer_size {
            return Err(RenderError("instance data exceeds device limits".into()));
        }
        if len > self.instances.size() {
            self.dirty.clear();
            self.dirty.push(0..count);
            self.instances = Self::buffer(
                device,
                len.next_power_of_two().min(device.limits().max_buffer_size),
            );
        }
        for dirty in self.dirty.drain(..) {
            let offset = dirty.start * size_of::<[f32; 14]>();
            queue.write_buffer(
                &self.instances,
                offset as u64,
                bytemuck::cast_slice(&self.staging[dirty]),
            );
        }
        Ok(())
    }
    pub(super) fn camera(&self, queue: &Queue, vp: Mat4) {
        if self.previous.get() != Some(vp) {
            queue.write_buffer(&self.camera, 0, bytemuck::bytes_of(&vp.to_cols_array()));
            self.previous.set(Some(vp));
        }
    }
    pub(super) fn draw(&self, pass: &mut RenderPass<'_>) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.group, &[]);
        pass.set_vertex_buffer(0, self.unit.slice(..));
        pass.set_vertex_buffer(1, self.instances.slice(..));
        for (id, range) in &self.batches {
            pass.set_bind_group(1, &self.bindings[*id].group, &[]);
            pass.draw(0..6, range.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Scene, Vec2, render_rgba};
    #[test]
    #[ignore = "requires an adapter"]
    fn exact_uv_unaligned_upload_and_alpha() {
        let mut scene = Scene::clear([0., 0., 1.]);
        let image = Image::rgba(
            3,
            2,
            vec![
                255, 0, 0, 255, 0, 255, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 255, 0, 0, 0,
                255, 0, 0, 128,
            ],
        )
        .unwrap();
        scene.quads.push(TexturedQuad::new(image, Vec2::splat(2.)));
        let result = render_rgba(&scene, 3, 2).unwrap();
        assert_eq!(
            result[..20],
            [
                255, 0, 0, 255, 0, 255, 0, 255, 255, 255, 0, 255, 0, 255, 255, 255, 0, 0, 255, 255
            ]
        );
        assert!((187..=189).contains(&result[20]) && (186..=188).contains(&result[22]));
        assert_eq!(result[23], 255);
    }
    #[test]
    #[ignore = "requires an adapter"]
    fn linear_filter_interpolates_in_linear_space() {
        let mut scene = Scene::clear([0.; 3]);
        let image = Image::rgba(2, 1, vec![0, 0, 0, 255, 255, 255, 255, 255]).unwrap();
        scene
            .quads
            .push(TexturedQuad::new(image.clone(), Vec2::splat(2.)));
        let nearest = render_rgba(&scene, 5, 1).unwrap();
        assert_eq!(nearest[4], 0);
        scene.quads[0].texture = image.with_filter(Filter::Linear);
        let linear = render_rgba(&scene, 5, 1).unwrap();
        assert!((187..=189).contains(&linear[8]));
        assert!(linear[4] > 0 && linear[4] < linear[8]);
    }
    #[test]
    #[ignore = "requires an adapter"]
    fn consecutive_instances_reuse_bindings() {
        let scene = Scene::clear([0.; 3]);
        let (gpu, _) = Gpu::new(&super::super::desktop_instance(), None, &scene).unwrap();
        let mut q = Quads::new(&gpu.device, TextureFormat::Rgba8UnormSrgb).unwrap();
        let a = TexturedQuad::new(Image::rgba(1, 1, vec![255; 4]).unwrap(), Vec2::ONE);
        let b = TexturedQuad::new(Image::rgba(7, 2, vec![0; 56]).unwrap(), Vec2::ONE);
        for _ in 0..3 {
            q.sync(&gpu.device, &gpu.queue, [&a, &a, &b, &a].into_iter())
                .unwrap();
            assert_eq!(q.bindings.len(), 2);
            assert_eq!(q.batches, [(0, 0..2), (1, 2..3), (0, 3..4)]);
        }
        drop(b);
        q.sync(&gpu.device, &gpu.queue, [&a].into_iter()).unwrap();
        assert_eq!(q.bindings.len(), 1);
        let linear = TexturedQuad::new(a.texture.clone().with_filter(Filter::Linear), Vec2::ONE);
        q.sync(&gpu.device, &gpu.queue, [&a, &linear].into_iter())
            .unwrap();
        assert_eq!(q.bindings.len(), 2);
        assert_eq!(q.uploads, 2);
        drop((a, linear));
        q.sync(&gpu.device, &gpu.queue, std::iter::empty()).unwrap();
        assert!(q.bindings.is_empty());
    }
}
