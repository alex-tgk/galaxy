use winit::{
    event::*,
    event_loop::EventLoop,
    keyboard::{KeyCode, PhysicalKey},
    window::{Window, WindowBuilder},
};
use wgpu::util::DeviceExt;
use cgmath::*;
use std::time::Instant;
use rand::Rng;

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct ParticleVertex {
    position: [f32; 3],
    color: [f32; 4],
    size: f32,
}

impl ParticleVertex {
    fn desc<'a>() -> wgpu::VertexBufferLayout<'a> {
        wgpu::VertexBufferLayout {
            array_stride: std::mem::size_of::<ParticleVertex>() as wgpu::BufferAddress,
            step_mode: wgpu::VertexStepMode::Vertex,
            attributes: &[
                wgpu::VertexAttribute {
                    offset: 0,
                    shader_location: 0,
                    format: wgpu::VertexFormat::Float32x3,
                },
                wgpu::VertexAttribute {
                    offset: std::mem::size_of::<[f32; 3]>() as wgpu::BufferAddress,
                    shader_location: 1,
                    format: wgpu::VertexFormat::Float32x4,
                },
                wgpu::VertexAttribute {
                    offset: (std::mem::size_of::<[f32; 3]>() + std::mem::size_of::<[f32; 4]>()) as wgpu::BufferAddress,
                    shader_location: 2,
                    format: wgpu::VertexFormat::Float32,
                },
            ]
        }
    }
}

#[repr(C)]
#[derive(Copy, Clone, Debug, bytemuck::Pod, bytemuck::Zeroable)]
struct Uniforms {
    view_proj: [[f32; 4]; 4],
}

#[derive(Debug)]
struct Particle {
    position: Point3<f32>,
    velocity: Vector3<f32>,
    color: [f32; 4],
    mass: f32,
    size: f32,
}

impl Particle {
    fn new() -> Self {
        let mut rng = rand::thread_rng();
        Self {
            position: Point3::new(
                rng.gen_range(-10.0..10.0),
                rng.gen_range(-10.0..10.0),
                rng.gen_range(-10.0..10.0),
            ),
            velocity: Vector3::new(
                rng.gen_range(-2.0..2.0),
                rng.gen_range(-2.0..2.0),
                rng.gen_range(-2.0..2.0),
            ),
            color: [rng.gen::<f32>(), rng.gen::<f32>(), rng.gen::<f32>(), 1.0],
            mass: rng.gen_range(0.1..2.0),
            size: rng.gen_range(0.1..0.5),
        }
    }

    fn update(&mut self, dt: f32, gravity: Vector3<f32>, boundaries: &Boundaries, attractors: &[Attractor], deflectors: &[Deflector]) {
        // Apply gravity
        self.velocity += gravity * dt;

        // Apply attractor forces
        for attractor in attractors {
            let direction = attractor.position - self.position;
            let distance = direction.magnitude();
            if distance > 0.1 {
                let force = attractor.strength / (distance * distance);
                self.velocity += direction.normalize() * force * dt;
            }
        }

        // Apply deflector forces
        for deflector in deflectors {
            let direction = self.position - deflector.position;
            let distance = direction.magnitude();
            if distance < deflector.radius {
                let force = deflector.strength / (distance * distance + 0.1);
                self.velocity += direction.normalize() * force * dt;
            }
        }

        // Update position
        self.position += self.velocity * dt;

        // Handle boundaries
        if boundaries.enabled {
            let bounds = boundaries.size;

            if self.position.x < -bounds || self.position.x > bounds {
                if boundaries.bounce {
                    self.velocity.x *= -boundaries.damping;
                    self.position.x = self.position.x.clamp(-bounds, bounds);
                } else {
                    self.position.x = if self.position.x < -bounds { bounds } else { -bounds };
                }
            }

            if self.position.y < -bounds || self.position.y > bounds {
                if boundaries.bounce {
                    self.velocity.y *= -boundaries.damping;
                    self.position.y = self.position.y.clamp(-bounds, bounds);
                } else {
                    self.position.y = if self.position.y < -bounds { bounds } else { -bounds };
                }
            }

            if self.position.z < -bounds || self.position.z > bounds {
                if boundaries.bounce {
                    self.velocity.z *= -boundaries.damping;
                    self.position.z = self.position.z.clamp(-bounds, bounds);
                } else {
                    self.position.z = if self.position.z < -bounds { bounds } else { -bounds };
                }
            }
        }
    }

    fn to_vertex(&self) -> ParticleVertex {
        ParticleVertex {
            position: [self.position.x, self.position.y, self.position.z],
            color: self.color,
            size: self.size,
        }
    }
}

#[derive(Debug, Clone)]
struct Camera {
    eye: Point3<f32>,
    target: Point3<f32>,
    up: Vector3<f32>,
    aspect: f32,
    fovy: f32,
    znear: f32,
    zfar: f32,
    speed: f32,
    sensitivity: f32,
    yaw: f32,
    pitch: f32,
}

impl Camera {
    fn new(aspect: f32) -> Self {
        Self {
            eye: Point3::new(0.0, 5.0, 10.0),
            target: Point3::new(0.0, 0.0, 0.0),
            up: Vector3::unit_y(),
            aspect,
            fovy: 45.0,
            znear: 0.1,
            zfar: 100.0,
            speed: 5.0,
            sensitivity: 0.002,
            yaw: -90.0,
            pitch: 0.0,
        }
    }

    fn build_view_projection_matrix(&self) -> Matrix4<f32> {
        let view = Matrix4::look_at_rh(self.eye, self.target, self.up);
        let proj = perspective(Deg(self.fovy), self.aspect, self.znear, self.zfar);
        proj * view
    }

    fn process_keyboard(&mut self, key: KeyCode, pressed: bool, dt: f32) {
        let speed = if pressed { self.speed * dt } else { 0.0 };

        let forward = (self.target - self.eye).normalize();
        let right = forward.cross(self.up).normalize();

        match key {
            KeyCode::KeyW => {
                self.eye += forward * speed;
                self.target += forward * speed;
            }
            KeyCode::KeyS => {
                self.eye -= forward * speed;
                self.target -= forward * speed;
            }
            KeyCode::KeyA => {
                self.eye -= right * speed;
                self.target -= right * speed;
            }
            KeyCode::KeyD => {
                self.eye += right * speed;
                self.target += right * speed;
            }
            _ => {}
        }
    }

    fn process_mouse(&mut self, dx: f64, dy: f64) {
        self.yaw += dx as f32 * self.sensitivity;
        self.pitch += dy as f32 * self.sensitivity;

        self.pitch = self.pitch.clamp(-89.0f32.to_radians(), 89.0f32.to_radians());

        let direction = Vector3::new(
            self.yaw.cos() * self.pitch.cos(),
            self.pitch.sin(),
            self.yaw.sin() * self.pitch.cos(),
        ).normalize();

        self.target = self.eye + direction;
    }

    fn process_scroll(&mut self, delta: f32) {
        let forward = (self.target - self.eye).normalize();
        self.eye += forward * delta * 0.5;
    }
}

#[derive(Debug, Clone)]
struct Attractor {
    position: Point3<f32>,
    strength: f32,
}

#[derive(Debug, Clone)]
struct Deflector {
    position: Point3<f32>,
    strength: f32,
    radius: f32,
}

#[derive(Debug, Clone)]
struct Boundaries {
    enabled: bool,
    size: f32,
    bounce: bool,
    damping: f32,
}

#[derive(Debug)]
struct SimulationParams {
    gravity: Vector3<f32>,
    particle_count: usize,
    time_scale: f32,
    paused: bool,
}

impl Default for SimulationParams {
    fn default() -> Self {
        Self {
            gravity: Vector3::new(0.0, -9.81, 0.0),
            particle_count: 1000,
            time_scale: 1.0,
            paused: false,
        }
    }
}

struct State {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    size: winit::dpi::PhysicalSize<u32>,
    render_pipeline: wgpu::RenderPipeline,
    vertex_buffer: wgpu::Buffer,
    uniform_buffer: wgpu::Buffer,
    uniform_bind_group: wgpu::BindGroup,
    depth_texture: wgpu::Texture,
    depth_view: wgpu::TextureView,
    particles: Vec<Particle>,
    camera: Camera,
    last_frame: Instant,
    keys_pressed: std::collections::HashSet<KeyCode>,
    mouse_pressed: bool,
    last_mouse_pos: (f64, f64),
    egui_platform: egui_winit::State,
    egui_ctx: egui::Context,
    egui_renderer: egui_wgpu::Renderer,
    simulation_params: SimulationParams,
    attractors: Vec<Attractor>,
    deflectors: Vec<Deflector>,
    boundaries: Boundaries,
    window: std::sync::Arc<Window>,
}

impl State {
    async fn new(window: Window) -> Self {
        let size = window.inner_size();
        let window = std::sync::Arc::new(window);

        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });

        let surface = instance.create_surface(window.clone()).unwrap();

        let adapter = instance.request_adapter(
            &wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            },
        ).await.unwrap();

        log::info!("Using adapter: {}", adapter.get_info().name);
        log::info!("Backend: {:?}", adapter.get_info().backend);

        let (device, queue) = adapter.request_device(
            &wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: wgpu::Limits::default(),
            },
            None,
        ).await.unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps.formats.iter()
            .copied()
            .find(|f| f.is_srgb())
            .unwrap_or(surface_caps.formats[0]);

        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        // Create depth texture
        let depth_texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Depth Texture"),
            size: wgpu::Extent3d {
                width: config.width,
                height: config.height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });

        let depth_view = depth_texture.create_view(&wgpu::TextureViewDescriptor::default());

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("Particle Shader"),
            source: wgpu::ShaderSource::Wgsl(include_str!("particle_shader.wgsl").into()),
        });

        // Create uniform buffer
        let camera = Camera::new(config.width as f32 / config.height as f32);
        let uniform_data = Uniforms {
            view_proj: camera.build_view_projection_matrix().into(),
        };

        let uniform_buffer = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("Uniform Buffer"),
            contents: bytemuck::cast_slice(&[uniform_data]),
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
        });

        let uniform_bind_group_layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::VERTEX,
                ty: wgpu::BindingType::Buffer {
                    ty: wgpu::BufferBindingType::Uniform,
                    has_dynamic_offset: false,
                    min_binding_size: None,
                },
                count: None,
            }],
            label: Some("Uniform Bind Group Layout"),
        });

        let uniform_bind_group = device.create_bind_group(&wgpu::BindGroupDescriptor {
            layout: &uniform_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: uniform_buffer.as_entire_binding(),
            }],
            label: Some("Uniform Bind Group"),
        });

        let render_pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("Particle Render Pipeline Layout"),
            bind_group_layouts: &[&uniform_bind_group_layout],
            push_constant_ranges: &[],
        });

        let render_pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("Particle Render Pipeline"),
            layout: Some(&render_pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: "vs_main",
                buffers: &[ParticleVertex::desc()],
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: "fs_main",
                targets: &[Some(wgpu::ColorTargetState {
                    format: config.format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::PointList,
                strip_index_format: None,
                front_face: wgpu::FrontFace::Ccw,
                cull_mode: None,
                polygon_mode: wgpu::PolygonMode::Fill,
                unclipped_depth: false,
                conservative: false,
            },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: wgpu::TextureFormat::Depth32Float,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState::default(),
            }),
            multisample: wgpu::MultisampleState {
                count: 1,
                mask: !0,
                alpha_to_coverage_enabled: false,
            },
            multiview: None,
        });

        // Initialize particles
        let simulation_params = SimulationParams::default();
        let particles: Vec<Particle> = (0..simulation_params.particle_count)
            .map(|_| Particle::new())
            .collect();

        let vertex_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("Particle Vertex Buffer"),
            size: (particles.len() * std::mem::size_of::<ParticleVertex>()) as wgpu::BufferAddress,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // Initialize EGUI
        let egui_ctx = egui::Context::default();
        let egui_platform = egui_winit::State::new(egui_ctx.clone(), egui::ViewportId::ROOT, &window, None, None);
        let egui_renderer = egui_wgpu::Renderer::new(&device, surface_format, Some(wgpu::TextureFormat::Depth32Float), 1);

        Self {
            window,
            surface,
            device,
            queue,
            config,
            size,
            render_pipeline,
            vertex_buffer,
            uniform_buffer,
            uniform_bind_group,
            depth_texture,
            depth_view,
            particles,
            camera,
            last_frame: Instant::now(),
            keys_pressed: std::collections::HashSet::new(),
            mouse_pressed: false,
            last_mouse_pos: (0.0, 0.0),
            egui_platform,
            egui_ctx,
            egui_renderer,
            simulation_params,
            attractors: vec![],
            deflectors: vec![],
            boundaries: Boundaries {
                enabled: true,
                size: 15.0,
                bounce: true,
                damping: 0.8,
            },
        }
    }

    pub fn window(&self) -> &Window {
        &*self.window
    }

    fn resize(&mut self, new_size: winit::dpi::PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.size = new_size;
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);

            self.camera.aspect = new_size.width as f32 / new_size.height as f32;

            // Recreate depth texture
            self.depth_texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Depth Texture"),
                size: wgpu::Extent3d {
                    width: self.config.width,
                    height: self.config.height,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Depth32Float,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            });
            self.depth_view = self.depth_texture.create_view(&wgpu::TextureViewDescriptor::default());
        }
    }

    fn input(&mut self, event: &WindowEvent) -> bool {
        match event {
            WindowEvent::KeyboardInput {
                event: KeyEvent {
                    physical_key: PhysicalKey::Code(key),
                    state,
                    ..
                },
                ..
            } => {
                match state {
                    ElementState::Pressed => { self.keys_pressed.insert(*key); }
                    ElementState::Released => { self.keys_pressed.remove(key); }
                }
                true
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                self.mouse_pressed = true;
                true
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                self.mouse_pressed = false;
                true
            }
            WindowEvent::CursorMoved { position, .. } => {
                if self.mouse_pressed {
                    let dx = position.x - self.last_mouse_pos.0;
                    let dy = position.y - self.last_mouse_pos.1;
                    self.camera.process_mouse(dx, dy);
                }
                self.last_mouse_pos = (position.x, position.y);
                true
            }
            WindowEvent::MouseWheel { delta, .. } => {
                match delta {
                    MouseScrollDelta::LineDelta(_, y) => {
                        self.camera.process_scroll(*y);
                    }
                    MouseScrollDelta::PixelDelta(pos) => {
                        self.camera.process_scroll(pos.y as f32 * 0.01);
                    }
                }
                true
            }
            _ => false,
        }
    }

    fn update(&mut self) {
        let now = Instant::now();
        let dt = (now - self.last_frame).as_secs_f32();
        self.last_frame = now;

        // Process keyboard input for camera movement
        for key in &self.keys_pressed.clone() {
            self.camera.process_keyboard(*key, true, dt);
        }

        if !self.simulation_params.paused {
            let scaled_dt = dt * self.simulation_params.time_scale;

            // Update particles
            for particle in &mut self.particles {
                particle.update(
                    scaled_dt,
                    self.simulation_params.gravity,
                    &self.boundaries,
                    &self.attractors,
                    &self.deflectors,
                );
            }
        }

        // Update vertex buffer with particle data
        let vertex_data: Vec<ParticleVertex> = self.particles
            .iter()
            .map(|p| p.to_vertex())
            .collect();

        self.queue.write_buffer(
            &self.vertex_buffer,
            0,
            bytemuck::cast_slice(&vertex_data),
        );

        // Update uniforms
        let uniform_data = Uniforms {
            view_proj: self.camera.build_view_projection_matrix().into(),
        };
        self.queue.write_buffer(
            &self.uniform_buffer,
            0,
            bytemuck::cast_slice(&[uniform_data]),
        );
    }

    fn render(&mut self) -> Result<(), wgpu::SurfaceError> {
        let output = self.surface.get_current_texture()?;
        let view = output.texture.create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("Render Encoder"),
        });

        // Render particles
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Particle Render Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.02,
                            g: 0.02,
                            b: 0.05,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.depth_view,
                    depth_ops: Some(wgpu::Operations {
                        load: wgpu::LoadOp::Clear(1.0),
                        store: wgpu::StoreOp::Store,
                    }),
                    stencil_ops: None,
                }),
                occlusion_query_set: None,
                timestamp_writes: None,
            });

            render_pass.set_pipeline(&self.render_pipeline);
            render_pass.set_bind_group(0, &self.uniform_bind_group, &[]);
            render_pass.set_vertex_buffer(0, self.vertex_buffer.slice(..));
            render_pass.draw(0..self.particles.len() as u32, 0..1);
        }

        // Render UI
        let egui_input = self.egui_platform.take_egui_input(&self.window);
        self.egui_ctx.begin_frame(egui_input);

        // UI Panel
        egui::Window::new("Particle Simulation Controls")
            .default_width(300.0)
            .show(&self.egui_ctx, |ui| {
                ui.heading("Simulation");

                ui.horizontal(|ui| {
                    if ui.button(if self.simulation_params.paused { "▶ Play" } else { "⏸ Pause" }).clicked() {
                        self.simulation_params.paused = !self.simulation_params.paused;
                    }
                    ui.label(format!("Speed: {:.1}x", self.simulation_params.time_scale));
                });

                ui.add(egui::Slider::new(&mut self.simulation_params.time_scale, 0.0..=5.0).text("Time Scale"));

                ui.separator();
                ui.heading("Gravity");
                ui.add(egui::Slider::new(&mut self.simulation_params.gravity.x, -20.0..=20.0).text("X"));
                ui.add(egui::Slider::new(&mut self.simulation_params.gravity.y, -20.0..=20.0).text("Y"));
                ui.add(egui::Slider::new(&mut self.simulation_params.gravity.z, -20.0..=20.0).text("Z"));

                ui.separator();
                ui.heading("Boundaries");
                ui.checkbox(&mut self.boundaries.enabled, "Enabled");
                if self.boundaries.enabled {
                    ui.add(egui::Slider::new(&mut self.boundaries.size, 5.0..=30.0).text("Size"));
                    ui.checkbox(&mut self.boundaries.bounce, "Bounce");
                    if self.boundaries.bounce {
                        ui.add(egui::Slider::new(&mut self.boundaries.damping, 0.1..=1.0).text("Damping"));
                    }
                }

                ui.separator();
                ui.heading("Attractors/Deflectors");

                if ui.button("Add Attractor at Origin").clicked() {
                    self.attractors.push(Attractor {
                        position: Point3::new(0.0, 0.0, 0.0),
                        strength: 5.0,
                    });
                }

                if ui.button("Add Deflector at Origin").clicked() {
                    self.deflectors.push(Deflector {
                        position: Point3::new(0.0, 0.0, 0.0),
                        strength: 10.0,
                        radius: 3.0,
                    });
                }

                if ui.button("Clear All").clicked() {
                    self.attractors.clear();
                    self.deflectors.clear();
                }

                ui.label(format!("Attractors: {}", self.attractors.len()));
                ui.label(format!("Deflectors: {}", self.deflectors.len()));

                ui.separator();
                ui.label(format!("Particles: {}", self.particles.len()));
                ui.label("Controls:");
                ui.label("• WASD - Move camera");
                ui.label("• Mouse drag - Look around");
                ui.label("• Scroll - Zoom");
            });

        let egui_output = self.egui_ctx.end_frame();

        // Render EGUI
        let screen_descriptor = egui_wgpu::ScreenDescriptor {
            size_in_pixels: [self.config.width, self.config.height],
            pixels_per_point: self.window.scale_factor() as f32,
        };

        let paint_jobs = self.egui_ctx.tessellate(egui_output.shapes, egui_output.pixels_per_point);

        for (id, image_delta) in &egui_output.textures_delta.set {
            self.egui_renderer.update_texture(&self.device, &self.queue, *id, image_delta);
        }

        self.egui_renderer.update_buffers(&self.device, &self.queue, &mut encoder, &paint_jobs, &screen_descriptor);

        let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("EGUI Render Pass"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Load,
                    store: wgpu::StoreOp::Store,
                },
            })],
            depth_stencil_attachment: None,
            occlusion_query_set: None,
            timestamp_writes: None,
        });

        self.egui_renderer.render(&mut render_pass, &paint_jobs, &screen_descriptor);
        drop(render_pass);

        for id in &egui_output.textures_delta.free {
            self.egui_renderer.free_texture(id);
        }

        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

pub async fn run() {
    env_logger::init();
    let event_loop = EventLoop::new().unwrap();
    let window = WindowBuilder::new()
        .with_title("3D Particle Simulation - AMD Graphics Demo")
        .with_inner_size(winit::dpi::LogicalSize::new(1280, 720))
        .build(&event_loop)
        .unwrap();

    let mut state = State::new(window).await;

    event_loop.run(move |event, elwt| {
        if let Event::WindowEvent { ref event, .. } = event {
            let _ = state.egui_platform.on_window_event(&state.window, event);
        }

        match event {
            Event::WindowEvent {
                ref event,
                window_id,
            } if window_id == state.window().id() => {
                if !state.input(event) {
                    match event {
                        WindowEvent::CloseRequested => elwt.exit(),
                        WindowEvent::Resized(physical_size) => {
                            state.resize(*physical_size);
                        }
                        WindowEvent::RedrawRequested => {
                            state.update();
                            match state.render() {
                                Ok(_) => {}
                                Err(wgpu::SurfaceError::Lost) => state.resize(state.size),
                                Err(wgpu::SurfaceError::OutOfMemory) => elwt.exit(),
                                Err(e) => eprintln!("{:?}", e),
                            }
                        }
                        _ => {}
                    }
                }
            }
            Event::AboutToWait => {
                state.window().request_redraw();
            }
            _ => {}
        }
    }).unwrap();
}

fn main() {
    pollster::block_on(run());
}