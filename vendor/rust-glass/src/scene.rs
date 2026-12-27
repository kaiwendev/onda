//! Moving pictures that the GPU paints itself: a few fullscreen shaders and meshes drawn into a
//! texture, which is then an image like any other.
//!
//! Everything in a scene is stored with its lowest row first, so draw the finished image with `v`
//! running backwards.
use std::collections::HashMap;
use std::sync::mpsc::{Receiver, channel};
use wgpu::util::DeviceExt;

/// As [`SceneDraw::target`]: the finished image.
pub const FINAL: usize = usize::MAX;
/// As one of [`SceneDraw::inputs`]: an empty texture.
pub const BLACK: usize = usize::MAX;

/// A texture between the draws.
#[derive(Debug)]
pub struct SceneTarget {
    /// Its size as a part of the finished image.
    pub scale: f32,
    /// Holds light brighter than white.
    pub deep: bool,
    /// Has smaller versions, made after each draw into it.
    pub mips: bool,
}
impl SceneTarget {
    /// Its size in pixels, for a finished image of `w` by `h`.
    pub fn size(&self, w: u32, h: u32) -> (u32, u32) {
        let part = |n: u32| ((n as f32 * self.scale).round() as u32).max(1);
        (part(w), part(h))
    }
}
/// How a draw joins what is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Blend {
    /// Over what is there. The color is multiplied by its alpha already.
    Premultiplied,
    /// Over what is there.
    Over,
    /// Light, as strong as its alpha.
    Glow,
    /// Light.
    Add,
}
/// One value of the corners of a [`Mesh`].
#[derive(Debug)]
pub struct Attribute {
    /// Its number in the shader.
    pub location: u32,
    /// How many numbers, 1 to 4.
    pub floats: u32,
    /// One per copy and not one per corner.
    pub instance: bool,
    /// Where it starts in the data.
    pub start: u64,
    /// The length of all its values together.
    pub bytes: u64,
}
/// Triangles or lines with a vertex shader of their own.
#[derive(Debug)]
pub struct Mesh {
    /// The vertex shader.
    pub shader: &'static str,
    /// The values of all attributes, and the numbers of the corners.
    pub data: &'static [u8],
    /// What the corners have.
    pub attributes: &'static [Attribute],
    /// Where the numbers of the corners start, 32 bits each.
    pub index: Option<u64>,
    /// How many corners are drawn.
    pub count: u32,
    /// How many copies are drawn.
    pub instances: u32,
    /// Lines and not triangles.
    pub lines: bool,
}
/// One draw. Its shader finds its values at binding 0, a sampler at 1 and the inputs from 2 on.
#[derive(Debug)]
pub struct SceneDraw {
    /// The place in [`Scene::targets`], or [`FINAL`].
    pub target: usize,
    /// The targets it reads, or [`BLACK`].
    pub inputs: &'static [usize],
    /// The fragment shader.
    pub shader: &'static str,
    /// Without one the whole target is filled.
    pub mesh: Option<Mesh>,
    /// Without it the draw replaces what is there.
    pub blend: Option<Blend>,
    /// How many of the values are for this draw.
    pub slots: usize,
}
/// All that is drawn for one moving picture.
#[derive(Debug)]
pub struct Scene {
    /// Its name.
    pub key: &'static str,
    /// The textures between the draws.
    pub targets: &'static [SceneTarget],
    /// The draws, in order.
    pub draws: &'static [SceneDraw],
}

pub(crate) struct SceneFrame {
    pub scene: &'static Scene,
    pub values: Vec<[f32; 4]>,
    pub clear: [f32; 3],
}

const FULL: &str = "@vertex fn main(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i / 2u) * 4.0 - 1.0, f32(i % 2u) * 4.0 - 1.0, 0.0, 1.0);
}";
const HALVE: &str = "@group(0) @binding(1) var soft: sampler;
@group(0) @binding(2) var from_: texture_2d<f32>;
@fragment fn main(@builtin(position) p: vec4<f32>) -> @location(0) vec4<f32> {
    let size = max(floor(vec2<f32>(textureDimensions(from_)) * 0.5), vec2<f32>(1.0));
    return textureSampleLevel(from_, soft, p.xy / size, 0.0);
}";
pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

fn format(deep: bool) -> wgpu::TextureFormat {
    if deep { wgpu::TextureFormat::Rgba16Float } else { FORMAT }
}

struct Pipes {
    draws: Vec<(wgpu::RenderPipeline, wgpu::BindGroupLayout, Option<(wgpu::Buffer, wgpu::Buffer)>)>,
    /// Makes the smaller versions, for flat and for deep textures.
    halve: Option<([wgpu::RenderPipeline; 2], wgpu::BindGroupLayout)>,
}
struct Textures {
    size: (u32, u32),
    /// All levels to read, and each to draw into.
    views: Vec<(wgpu::TextureView, Vec<wgpu::TextureView>)>,
    buffers: Vec<wgpu::Buffer>,
    groups: Vec<wgpu::BindGroup>,
    halve: Vec<Vec<wgpu::BindGroup>>,
}
/// Shaders take a while to compile, so another thread does it.
enum State {
    Making(Receiver<Pipes>),
    Ready(Pipes),
    Failed,
}
/// What is kept of the scene that was drawn last.
pub(crate) struct Player {
    key: &'static str,
    state: State,
    textures: Option<Textures>,
    sampler: wgpu::Sampler,
    black: wgpu::TextureView,
}

fn layout(device: &wgpu::Device, inputs: usize, values: bool) -> wgpu::BindGroupLayout {
    let mut entries = Vec::new();
    let mut add = |binding: u32, visibility, ty| entries.push(wgpu::BindGroupLayoutEntry { binding, visibility, ty, count: None });
    if values {
        add(0, wgpu::ShaderStages::VERTEX_FRAGMENT, wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None })
    }
    if inputs > 0 {
        add(1, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering))
    }
    for i in 0..inputs {
        add(2 + i as u32, wgpu::ShaderStages::FRAGMENT, wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false })
    }
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: Some("scene"), entries: &entries })
}
fn blend(b: Blend) -> wgpu::BlendState {
    use wgpu::{BlendComponent, BlendFactor as F, BlendOperation::Add};
    let c = |src_factor, dst_factor| BlendComponent { src_factor, dst_factor, operation: Add };
    let over = c(F::One, F::OneMinusSrcAlpha);
    match b {
        Blend::Premultiplied => wgpu::BlendState { color: over, alpha: over },
        Blend::Over => wgpu::BlendState { color: c(F::SrcAlpha, F::OneMinusSrcAlpha), alpha: over },
        Blend::Glow => wgpu::BlendState { color: c(F::SrcAlpha, F::One), alpha: c(F::SrcAlpha, F::One) },
        Blend::Add => wgpu::BlendState { color: c(F::One, F::One), alpha: c(F::Zero, F::One) },
    }
}
fn pipeline(device: &wgpu::Device, group: &wgpu::BindGroupLayout, shader: &str, mesh: Option<&Mesh>, target: wgpu::TextureFormat, b: Option<Blend>) -> wgpu::RenderPipeline {
    let module = |s: &str| device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("scene"), source: wgpu::ShaderSource::Wgsl(s.into()) });
    let (vs, fs) = (module(mesh.map_or(FULL, |m| m.shader)), module(shader));
    let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: Some("scene"), bind_group_layouts: &[Some(group)], immediate_size: 0 });
    let attributes: Vec<[wgpu::VertexAttribute; 1]> = mesh.iter().flat_map(|m| m.attributes).map(|a| {
        let format = [wgpu::VertexFormat::Float32, wgpu::VertexFormat::Float32x2, wgpu::VertexFormat::Float32x3, wgpu::VertexFormat::Float32x4][a.floats as usize - 1];
        [wgpu::VertexAttribute { format, offset: 0, shader_location: a.location }]
    }).collect();
    let buffers: Vec<_> = mesh.iter().flat_map(|m| m.attributes).zip(&attributes).map(|(a, at)| Some(wgpu::VertexBufferLayout {
        array_stride: a.floats as u64 * 4,
        step_mode: if a.instance { wgpu::VertexStepMode::Instance } else { wgpu::VertexStepMode::Vertex },
        attributes: at,
    })).collect();
    device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("scene"),
        layout: Some(&layout),
        vertex: wgpu::VertexState { module: &vs, entry_point: Some("main"), compilation_options: Default::default(), buffers: &buffers },
        primitive: wgpu::PrimitiveState { topology: if mesh.is_some_and(|m| m.lines) { wgpu::PrimitiveTopology::LineList } else { wgpu::PrimitiveTopology::TriangleList }, ..Default::default() },
        depth_stencil: None,
        multisample: Default::default(),
        fragment: Some(wgpu::FragmentState { module: &fs, entry_point: Some("main"), compilation_options: Default::default(), targets: &[Some(wgpu::ColorTargetState { format: target, blend: b.map(blend), write_mask: wgpu::ColorWrites::ALL })] }),
        multiview_mask: None,
        cache: None,
    })
}
fn make(device: &wgpu::Device, scene: &'static Scene) -> Pipes {
    let mut buffers: HashMap<usize, (wgpu::Buffer, wgpu::Buffer)> = HashMap::new();
    let draws = scene.draws.iter().map(|d| {
        let group = layout(device, d.inputs.len(), true);
        let deep = scene.targets.get(d.target).is_some_and(|t| t.deep);
        let pipe = pipeline(device, &group, d.shader, d.mesh.as_ref(), format(deep), d.blend);
        let data = d.mesh.as_ref().map(|m| buffers.entry(m.data.as_ptr() as usize).or_insert_with(|| {
            let buffer = |usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("scene"), contents: m.data, usage });
            (buffer(wgpu::BufferUsages::VERTEX), buffer(wgpu::BufferUsages::INDEX))
        }).clone());
        (pipe, group, data)
    }).collect();
    let halve = scene.targets.iter().any(|t| t.mips).then(|| {
        let group = layout(device, 1, false);
        ([false, true].map(|deep| pipeline(device, &group, HALVE, None, format(deep), None)), group)
    });
    Pipes { draws, halve }
}
fn pass<'a>(enc: &'a mut wgpu::CommandEncoder, view: &wgpu::TextureView, clear: Option<wgpu::Color>) -> wgpu::RenderPass<'a> {
    enc.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("scene"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations { load: clear.map_or(wgpu::LoadOp::Load, wgpu::LoadOp::Clear), store: wgpu::StoreOp::Store },
        })],
        ..Default::default()
    })
}

impl Player {
    pub fn new(device: &wgpu::Device, scene: &'static Scene) -> Self {
        let (send, get) = channel();
        let theirs = device.clone();
        let state = match std::thread::Builder::new().name("scene".into()).spawn(move || drop(send.send(make(&theirs, scene)))) {
            Ok(_) => State::Making(get),
            Err(_) => State::Failed,
        };
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { label: Some("scene"), mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::MipmapFilterMode::Linear, ..Default::default() });
        // wgpu clears new textures.
        let black = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("scene"), size: wgpu::Extent3d { width: 1, height: 1, depth_or_array_layers: 1 }, mip_level_count: 1, sample_count: 1,
            dimension: wgpu::TextureDimension::D2, format: FORMAT, usage: wgpu::TextureUsages::TEXTURE_BINDING, view_formats: &[],
        }).create_view(&Default::default());
        Self { key: scene.key, state, textures: None, sampler, black }
    }
    pub fn plays(&self, scene: &Scene) -> bool {
        self.key == scene.key
    }
    fn textures(&self, device: &wgpu::Device, scene: &Scene, pipes: &Pipes, size: (u32, u32)) -> Textures {
        let views: Vec<_> = scene.targets.iter().map(|t| {
            let (width, height) = t.size(size.0, size.1);
            let levels = if t.mips { 32 - width.max(height).leading_zeros() } else { 1 };
            let texture = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("scene"), size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 }, mip_level_count: levels, sample_count: 1,
                dimension: wgpu::TextureDimension::D2, format: format(t.deep), usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[],
            });
            let one = |base_mip_level| texture.create_view(&wgpu::TextureViewDescriptor { base_mip_level, mip_level_count: Some(1), ..Default::default() });
            (texture.create_view(&Default::default()), (0..levels).map(one).collect::<Vec<_>>())
        }).collect();
        let buffers: Vec<_> = scene.draws.iter().map(|d| device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("scene"), size: d.slots as u64 * 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false,
        })).collect();
        let group = |layout: &wgpu::BindGroupLayout, values: Option<&wgpu::Buffer>, inputs: &[&wgpu::TextureView]| {
            let mut entries = Vec::new();
            entries.extend(values.map(|b| wgpu::BindGroupEntry { binding: 0, resource: b.as_entire_binding() }));
            if !inputs.is_empty() {
                entries.push(wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::Sampler(&self.sampler) })
            }
            entries.extend(inputs.iter().enumerate().map(|(i, v)| wgpu::BindGroupEntry { binding: 2 + i as u32, resource: wgpu::BindingResource::TextureView(v) }));
            device.create_bind_group(&wgpu::BindGroupDescriptor { label: Some("scene"), layout, entries: &entries })
        };
        let groups = scene.draws.iter().zip(&pipes.draws).zip(&buffers).map(|((d, p), b)| {
            let inputs: Vec<_> = d.inputs.iter().map(|i| views.get(*i).map_or(&self.black, |v| &v.0)).collect();
            group(&p.1, Some(b), &inputs)
        }).collect();
        let halve = views.iter().map(|(_, levels)| match &pipes.halve {
            Some((_, l)) => levels[..levels.len() - 1].iter().map(|v| group(l, None, &[v])).collect(),
            None => Vec::new(),
        }).collect();
        Textures { size, views, buffers, groups, halve }
    }
    /// Draws the scene into `out`. Until its shaders are there it is one plain color.
    pub fn draw(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, frame: &SceneFrame, out: &wgpu::TextureView, size: (u32, u32)) {
        if let State::Making(get) = &self.state {
            match get.try_recv() {
                Ok(p) => self.state = State::Ready(p),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => self.state = State::Failed,
                Err(std::sync::mpsc::TryRecvError::Empty) => {}
            }
        }
        let [r, g, b] = frame.clear.map(f64::from);
        let back = wgpu::Color { r, g, b, a: 1. };
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("scene") });
        let State::Ready(pipes) = &self.state else {
            drop(pass(&mut enc, out, Some(back)));
            queue.submit([enc.finish()]);
            return;
        };
        let scene = frame.scene;
        if self.textures.as_ref().is_none_or(|t| t.size != size) {
            self.textures = Some(self.textures(device, scene, pipes, size));
        }
        let t = self.textures.as_ref().expect("made above");
        let mut from = 0;
        let mut begun = vec![false; scene.targets.len() + 1];
        for (i, d) in scene.draws.iter().enumerate() {
            let Some(values) = frame.values.get(from..from + d.slots) else { break };
            from += d.slots;
            queue.write_buffer(&t.buffers[i], 0, bytemuck::cast_slice(values));
            let target = d.target.min(scene.targets.len());
            let clear = (!std::mem::replace(&mut begun[target], true)).then_some(if d.target == FINAL { back } else { wgpu::Color::TRANSPARENT });
            let view = t.views.get(d.target).map_or(out, |v| &v.1[0]);
            let (pipe, _, data) = &pipes.draws[i];
            let mut rp = pass(&mut enc, view, clear);
            rp.set_pipeline(pipe);
            rp.set_bind_group(0, &t.groups[i], &[]);
            match d.mesh.as_ref().zip(data.as_ref()) {
                Some((m, (corners, index))) => {
                    for (slot, a) in m.attributes.iter().enumerate() {
                        rp.set_vertex_buffer(slot as u32, corners.slice(a.start..a.start + a.bytes))
                    }
                    match m.index {
                        Some(start) => {
                            rp.set_index_buffer(index.slice(start..start + m.count as u64 * 4), wgpu::IndexFormat::Uint32);
                            rp.draw_indexed(0..m.count, 0, 0..m.instances)
                        }
                        None => rp.draw(0..m.count, 0..m.instances),
                    }
                }
                None => rp.draw(0..3, 0..1),
            }
            drop(rp);
            if let (Some(kind), Some((halve, _))) = (scene.targets.get(d.target).filter(|t| t.mips), &pipes.halve) {
                for (level, group) in t.halve[d.target].iter().enumerate() {
                    let mut rp = pass(&mut enc, &t.views[d.target].1[level + 1], Some(wgpu::Color::TRANSPARENT));
                    rp.set_pipeline(&halve[kind.deep as usize]);
                    rp.set_bind_group(0, group, &[]);
                    rp.draw(0..3, 0..1)
                }
            }
        }
        queue.submit([enc.finish()]);
    }
}
