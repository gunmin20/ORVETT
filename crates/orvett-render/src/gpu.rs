mod quad;
use super::{Camera2D, Mat4, Scene, Vertex};
use std::{cell::Cell, fmt, sync::mpsc};
use wgpu::util::DeviceExt;
use wgpu::*;

// wgpu 24 initializes every requested backend eagerly. A broken EGL loader
// can panic before adapter selection, even on a working Vulkan host.
fn desktop_instance() -> Instance {
    Instance::new(&InstanceDescriptor {
        backends: Backends::VULKAN | Backends::DX12 | Backends::METAL,
        ..Default::default()
    })
}

struct GpuMesh {
    uniform: Buffer,
    group: BindGroup,
    model: Mat4,
    last: Cell<Option<Mat4>>,
    vertices: Buffer,
    indices: Buffer,
    count: u32,
}

#[derive(Debug)]
pub struct RenderError(String);
impl fmt::Display for RenderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for RenderError {}

struct Gpu {
    device: Device,
    queue: Queue,
    camera: Option<Camera2D>,
    clear: Color,
    quads: Option<quad::Quads>,
    meshes: Vec<GpuMesh>,
    pipeline: Option<RenderPipeline>,
}

impl Gpu {
    fn new(
        instance: &Instance,
        surface: Option<&Surface<'_>>,
        scene: &Scene,
    ) -> Result<(Self, Adapter), RenderError> {
        let adapter = pollster::block_on(instance.request_adapter(&RequestAdapterOptions {
            compatible_surface: surface,
            ..Default::default()
        }))
        .ok_or_else(|| RenderError("no compatible GPU adapter".into()))?;
        let info = adapter.get_info();
        eprintln!(
            "Orvett adapter {} ({:?}, {:?}, {})",
            info.name, info.backend, info.device_type, info.driver_info
        );
        let (device, queue) = pollster::block_on(adapter.request_device(
            &DeviceDescriptor {
                required_limits: Limits::downlevel_defaults().using_resolution(adapter.limits()),
                ..Default::default()
            },
            None,
        ))
        .map_err(|e| RenderError(format!("device initialization failed: {e}")))?;
        let [r, g, b] = scene.background;
        Ok((
            Self {
                device,
                queue,
                camera: scene.camera,
                quads: None,
                meshes: Vec::new(),
                pipeline: None,
                clear: Color { r, g, b, a: 1. },
            },
            adapter,
        ))
    }

    fn prepare(&mut self, scene: &Scene, format: TextureFormat) -> Result<(), RenderError> {
        if !scene.meshes.is_empty() {
            self.pipeline = Some(Self::pipeline(
                &self.device,
                format,
                include_str!("color.wgsl"),
            )?);
        }
        let limit = self.device.limits().max_buffer_size;
        for mesh in &scene.meshes {
            let vertices = bytemuck::cast_slice(mesh.vertices());
            let indices = bytemuck::cast_slice(mesh.indices());
            if vertices.len().max(indices.len()) as u64 > limit {
                return Err(RenderError("mesh exceeds device buffer limit".into()));
            }
            let upload = |contents, usage| {
                self.device.create_buffer_init(&util::BufferInitDescriptor {
                    label: None,
                    contents,
                    usage,
                })
            };
            let uniform = self.device.create_buffer(&BufferDescriptor {
                label: Some("model to clip"),
                size: 64,
                usage: BufferUsages::UNIFORM | BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let group = self.device.create_bind_group(&BindGroupDescriptor {
                label: None,
                layout: &self.pipeline.as_ref().unwrap().get_bind_group_layout(0),
                entries: &[BindGroupEntry {
                    binding: 0,
                    resource: uniform.as_entire_binding(),
                }],
            });
            self.meshes.push(GpuMesh {
                uniform,
                group,
                model: mesh.transform.matrix(),
                last: Cell::new(None),
                vertices: upload(vertices, BufferUsages::VERTEX),
                indices: upload(indices, BufferUsages::INDEX),
                count: mesh.indices().len() as u32,
            });
        }
        self.sync_quads(scene, format)
    }
    fn sync_quads(&mut self, scene: &Scene, format: TextureFormat) -> Result<(), RenderError> {
        if self.quads.is_none() && scene.textured_draws().next().is_some() {
            self.quads = Some(quad::Quads::new(&self.device, format)?);
        }
        if let Some(quads) = &mut self.quads {
            quads.sync(&self.device, &self.queue, scene.textured_draws())?;
        }
        Ok(())
    }
    fn matrices(&self, size: [u32; 2]) -> Result<(), RenderError> {
        let vp = if let Some(c) = self.camera {
            c.projection(size).map_err(|e| RenderError(e.to_string()))? * c.view()
        } else {
            Mat4::IDENTITY
        };
        if let Some(q) = &self.quads {
            q.camera(&self.queue, vp);
        }
        for mesh in &self.meshes {
            let mvp = vp * mesh.model;
            if mesh.last.get() != Some(mvp) {
                self.queue
                    .write_buffer(&mesh.uniform, 0, bytemuck::bytes_of(&mvp.to_cols_array()));
                mesh.last.set(Some(mvp));
            }
        }
        Ok(())
    }

    fn pipeline(
        device: &Device,
        format: TextureFormat,
        source: &str,
    ) -> Result<RenderPipeline, RenderError> {
        Self::create_pipeline(
            device,
            format,
            source,
            &[VertexBufferLayout {
                array_stride: size_of::<Vertex>() as u64,
                step_mode: VertexStepMode::Vertex,
                attributes: &vertex_attr_array![0=>Float32x2,1=>Float32x3],
            }],
            None,
        )
    }
    fn create_pipeline(
        device: &Device,
        format: TextureFormat,
        source: &str,
        buffers: &[VertexBufferLayout<'_>],
        blend: Option<BlendState>,
    ) -> Result<RenderPipeline, RenderError> {
        device.push_error_scope(ErrorFilter::Validation);
        let module = device.create_shader_module(ShaderModuleDescriptor {
            label: Some("Orvett 2D"),
            source: ShaderSource::Wgsl(source.into()),
        });
        if let Some(e) = pollster::block_on(device.pop_error_scope()) {
            return Err(RenderError(format!("WGSL validation failed: {e}")));
        }
        device.push_error_scope(ErrorFilter::Validation);
        let pipeline = device.create_render_pipeline(&RenderPipelineDescriptor {
            label: Some("Orvett 2D"),
            layout: None,
            vertex: VertexState {
                module: &module,
                entry_point: Some("vs_main"),
                compilation_options: Default::default(),
                buffers,
            },
            fragment: Some(FragmentState {
                module: &module,
                entry_point: Some("fs_main"),
                compilation_options: Default::default(),
                targets: &[Some(ColorTargetState {
                    format,
                    blend,
                    write_mask: ColorWrites::ALL,
                })],
            }),
            primitive: Default::default(),
            depth_stencil: None,
            multisample: Default::default(),
            multiview: None,
            cache: None,
        });
        if let Some(e) = pollster::block_on(device.pop_error_scope()) {
            return Err(RenderError(format!("pipeline validation failed: {e}")));
        }
        Ok(pipeline)
    }

    fn encode(&self, view: &TextureView) -> CommandEncoder {
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&RenderPassDescriptor {
                color_attachments: &[Some(RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: Operations {
                        load: LoadOp::Clear(self.clear),
                        store: StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            if let Some(pipeline) = &self.pipeline {
                pass.set_pipeline(pipeline);
                for mesh in &self.meshes {
                    pass.set_bind_group(0, &mesh.group, &[]);
                    pass.set_vertex_buffer(0, mesh.vertices.slice(..));
                    pass.set_index_buffer(mesh.indices.slice(..), IndexFormat::Uint32);
                    pass.draw_indexed(0..mesh.count, 0, 0..1);
                }
            }
            if let Some(q) = &self.quads {
                q.draw(&mut pass);
            }
        }
        encoder
    }
}

/// Owns the surface target and GPU state until suspension or shutdown.
pub struct SurfaceRenderer {
    surface: Surface<'static>,
    gpu: Gpu,
    config: SurfaceConfiguration,
    active: bool,
}

impl SurfaceRenderer {
    pub fn new(
        target: impl Into<SurfaceTarget<'static>>,
        scene: &Scene,
        width: u32,
        height: u32,
    ) -> Result<Self, RenderError> {
        let instance = desktop_instance();
        let surface = instance
            .create_surface(target)
            .map_err(|e| RenderError(format!("surface creation failed: {e}")))?;
        let (mut gpu, adapter) = Gpu::new(&instance, Some(&surface), scene)?;
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .ok_or_else(|| RenderError("unsupported surface".into()))?;
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(TextureFormat::is_srgb)
        {
            config.format = format;
        }
        gpu.prepare(scene, config.format)?;
        let mut renderer = Self {
            surface,
            gpu,
            config,
            active: false,
        };
        renderer.resize(width, height);

        Ok(renderer)
    }

    pub fn resize(&mut self, width: u32, height: u32) {
        let limit = self.gpu.device.limits().max_texture_dimension_2d;
        self.active = valid_size(width, height, limit);
        if self.active {
            self.config.width = width;
            self.config.height = height;
            self.surface.configure(&self.gpu.device, &self.config);
        }
    }

    /// Refresh per-draw transforms. Geometry remains resident until suspension.
    pub fn update(&mut self, scene: &Scene) -> Result<(), RenderError> {
        if scene.meshes.len() != self.gpu.meshes.len() {
            return Err(RenderError("mesh count changed after upload".into()));
        }
        self.gpu.sync_quads(scene, self.config.format)?;
        self.gpu.camera = scene.camera;
        for (gpu, mesh) in self.gpu.meshes.iter_mut().zip(&scene.meshes) {
            gpu.model = mesh.transform.matrix();
        }

        Ok(())
    }

    /// Transient acquisition failures skip this frame. The host schedules the next redraw.
    pub fn draw(&self, before_present: impl FnOnce()) -> Result<(), RenderError> {
        if !self.active {
            return Ok(());
        }
        self.gpu.matrices([self.config.width, self.config.height])?;
        let frame = match self.surface.get_current_texture() {
            Ok(frame) => frame,
            Err(SurfaceError::Lost | SurfaceError::Outdated) => {
                self.surface.configure(&self.gpu.device, &self.config);
                return Ok(());
            }
            Err(SurfaceError::Timeout) => return Ok(()),
            Err(e) => return Err(RenderError(format!("acquiring surface texture: {e}"))),
        };
        let view = frame.texture.create_view(&Default::default());
        self.gpu.queue.submit([self.gpu.encode(&view).finish()]);
        before_present();
        frame.present();
        Ok(())
    }
}

fn valid_size(w: u32, h: u32, max: u32) -> bool {
    (1..=max).contains(&w) && (1..=max).contains(&h)
}

/// Render a single frame to tightly packed sRGB RGBA bytes without a display.
/// This diagnostic path creates a fresh device and blocks for readback.
pub fn render_rgba(scene: &Scene, width: u32, height: u32) -> Result<Vec<u8>, RenderError> {
    let (mut gpu, _) = Gpu::new(&desktop_instance(), None, scene)?;
    gpu.prepare(scene, TextureFormat::Rgba8UnormSrgb)?;
    let limits = gpu.device.limits();
    if !valid_size(width, height, limits.max_texture_dimension_2d) {
        return Err(RenderError("invalid texture size".into()));
    }
    gpu.matrices([width, height])?;
    let row = width * 4;
    let stride = row.next_multiple_of(COPY_BYTES_PER_ROW_ALIGNMENT);
    let size = u64::from(stride) * u64::from(height);
    if size > limits.max_buffer_size {
        return Err(RenderError("readback exceeds device limits".into()));
    }
    let extent = Extent3d {
        width,
        height,
        depth_or_array_layers: 1,
    };
    let texture = gpu.device.create_texture(&TextureDescriptor {
        label: Some("offscreen"),
        size: extent,
        mip_level_count: 1,
        sample_count: 1,
        dimension: TextureDimension::D2,
        format: TextureFormat::Rgba8UnormSrgb,
        usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let buffer = gpu.device.create_buffer(&BufferDescriptor {
        label: Some("readback"),
        size,
        usage: BufferUsages::MAP_READ | BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = gpu.encode(&texture.create_view(&Default::default()));
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        TexelCopyBufferInfo {
            buffer: &buffer,
            layout: TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(stride),
                rows_per_image: None,
            },
        },
        extent,
    );
    gpu.queue.submit([encoder.finish()]);
    let slice = buffer.slice(..);
    let (send, recv) = mpsc::channel();
    slice.map_async(MapMode::Read, move |r| {
        let _ = send.send(r);
    });
    gpu.device.poll(Maintain::Wait);
    recv.recv()
        .map_err(|e| RenderError(e.to_string()))?
        .map_err(|e| RenderError(e.to_string()))?;
    let mut pixels = Vec::with_capacity(row as usize * height as usize);
    for line in slice.get_mapped_range().chunks_exact(stride as usize) {
        pixels.extend_from_slice(&line[..row as usize]);
    }
    buffer.unmap();
    Ok(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn surface_bounds() {
        for (w, h) in [(0, 1), (1, 0), (0, 0), (4097, 2), (2, 4097)] {
            assert!(!valid_size(w, h, 4096));
        }
        assert!(valid_size(1, 4096, 4096));
    }
    #[test]
    #[ignore = "requires an adapter"]
    fn clear_and_strip_row_padding() {
        let pixels = render_rgba(&Scene::clear([0., 0., 1.]), 65, 9).unwrap();
        assert_eq!(pixels, [0, 0, 255, 255].repeat(65 * 9));
    }

    #[test]
    #[ignore = "requires an adapter"]
    fn triangle_coverage_and_gradient() {
        let image = render_rgba(&Scene::triangle(), 128, 128).unwrap();
        let at = |x: usize, y: usize| &image[4 * (128 * y + x)..][..4];
        assert_eq!(at(0, 0), at(127, 127));
        assert!(at(64, 30)[0] > 210 && at(64, 30)[1] < 140);
        assert!(at(44, 96)[1] > 200 && at(84, 96)[2] > 200);
        assert_ne!(at(64, 64), at(0, 0));
    }

    #[test]
    #[ignore = "requires an adapter"]
    fn shader_errors_are_returned() {
        let (gpu, _) = Gpu::new(&desktop_instance(), None, &Scene::triangle()).unwrap();
        for (source, kind) in [("invalid wgsl", "WGSL"), ("fn unused() {}", "pipeline")] {
            let err =
                Gpu::pipeline(&gpu.device, TextureFormat::Rgba8UnormSrgb, source).unwrap_err();
            assert!(err.to_string().contains(kind));
        }
    }
    #[test]
    #[ignore = "requires an adapter"]
    fn indexed_quads_cover_both_halves_and_overlap_in_order() {
        use crate::Mesh;
        let quad = |left, right, color| {
            Mesh::new(
                [[left, 0.8], [right, 0.8], [right, -0.8], [left, -0.8]]
                    .map(|p| Vertex::new(p, color))
                    .to_vec(),
                vec![0, 1, 2, 0, 2, 3],
            )
            .unwrap()
        };
        let mut scene = Scene::clear([0.; 3]);
        scene.meshes.push(quad(-0.9, 0.3, [1., 0., 0.]));
        scene.meshes.push(quad(-0.3, 0.9, [0., 1., 0.]));
        let image = render_rgba(&scene, 100, 80).unwrap();
        for y in 10..70 {
            for x in 6..94 {
                let expected = if x < 35 {
                    [255, 0, 0, 255]
                } else {
                    [0, 255, 0, 255]
                };
                assert_eq!(image[(y * 100 + x) * 4..][..4], expected, "({x},{y})");
            }
        }
        assert_eq!(image[..4], [0, 0, 0, 255]);
    }
}
