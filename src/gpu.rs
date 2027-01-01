// SPDX-License-Identifier: MPL-2.0
use crate::paint::{Canvas, Quad, SIDE};
use anyhow::{Context, Result};
use wgpu::{self as w, util::DeviceExt};

pub struct Display {
    surface: w::Surface<'static>,
    config: w::SurfaceConfiguration,
    gpu: Gpu,
}

impl Display {
    /// A winit window or a host-owned Metal layer can supply the surface.
    pub fn new(instance: &w::Instance, surface: w::Surface<'static>) -> Result<Self> {
        let adapter = Gpu::adapter(instance, Some(&surface))?;
        let mut config = surface
            .get_default_config(&adapter, 1, 1)
            .context("No display configuration")?;
        if let Some(format) = surface
            .get_capabilities(&adapter)
            .formats
            .into_iter()
            .find(|f| !f.is_srgb())
        {
            config.format = format;
        }
        config.width = 0;
        let gpu = Gpu::new(&adapter, config.format)?;
        Ok(Self {
            surface,
            config,
            gpu,
        })
    }

    pub fn present(&mut self, canvas: &mut Canvas) -> Result<bool> {
        use w::CurrentSurfaceTexture::*;
        let size = canvas.size;
        if size.contains(&0) {
            return Ok(true);
        }
        if [self.config.width, self.config.height] != size {
            [self.config.width, self.config.height] = size;
            self.surface.configure(&self.gpu.device, &self.config);
        }
        let frame = match self.surface.get_current_texture() {
            Success(f) => f,
            Suboptimal(f) => {
                self.config.width = 0;
                f
            }
            Outdated | Lost => {
                self.config.width = 0;
                return Ok(false);
            }
            Timeout => return Ok(false),
            Occluded => return Ok(true),
            e => anyhow::bail!("Surface error: {e:?}"),
        };
        self.gpu.draw(canvas, &frame.texture);
        self.gpu.queue.present(frame);
        Ok(true)
    }
}

struct Gpu {
    device: w::Device,
    queue: w::Queue,
    pipeline: w::RenderPipeline,
    atlas: w::Texture,
    bind: w::BindGroup,
}

impl Gpu {
    fn adapter(instance: &w::Instance, surface: Option<&w::Surface>) -> Result<w::Adapter> {
        Ok(pollster::block_on(instance.request_adapter(
            &w::RequestAdapterOptions {
                compatible_surface: surface,
                ..Default::default()
            },
        ))?)
    }
    fn new(adapter: &w::Adapter, format: w::TextureFormat) -> Result<Self> {
        let (device, queue) = pollster::block_on(adapter.request_device(&w::DeviceDescriptor {
            // Quad passes five locations between shader stages. Some Metal devices
            // expose fewer than the WebGPU default of sixteen.
            required_limits: w::Limits {
                max_inter_stage_shader_variables: 5,
                ..Default::default()
            },
            ..Default::default()
        }))?;
        let code = include_str!("desk.wgsl").replace("SRGB_TARGET", &format.is_srgb().to_string());
        let module = device.create_shader_module(w::ShaderModuleDescriptor {
            label: Some("Desk"),
            source: w::ShaderSource::Wgsl(code.into()),
        });
        let pipeline=device.create_render_pipeline(&w::RenderPipelineDescriptor{
            label:Some("Desk"),layout:None,
            vertex:w::VertexState{module:&module,entry_point:Some("vertex"),compilation_options:Default::default(),
                buffers:&[Some(w::VertexBufferLayout{array_stride:size_of::<Quad>() as u64,
                    step_mode:w::VertexStepMode::Instance,
                    attributes:&w::vertex_attr_array![0=>Float32x4,1=>Float32x4,2=>Float32x4,3=>Float32x4,4=>Float32x2]})]},
            primitive:Default::default(),depth_stencil:None,multisample:Default::default(),
            fragment:Some(w::FragmentState{module:&module,entry_point:Some("fragment"),compilation_options:Default::default(),
                targets:&[Some(w::ColorTargetState{format,blend:Some(w::BlendState::PREMULTIPLIED_ALPHA_BLENDING),write_mask:w::ColorWrites::ALL})]}),
            multiview_mask:None,cache:None,
        });
        let atlas = device.create_texture(&w::TextureDescriptor {
            label: Some("Glyph and artwork masks"),
            size: w::Extent3d {
                width: SIDE,
                height: SIDE,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: w::TextureDimension::D2,
            format: w::TextureFormat::R8Unorm,
            usage: w::TextureUsages::COPY_DST | w::TextureUsages::TEXTURE_BINDING,
            view_formats: &[],
        });
        let bind = device.create_bind_group(&w::BindGroupDescriptor {
            label: None,
            layout: &pipeline.get_bind_group_layout(0),
            entries: &[w::BindGroupEntry {
                binding: 0,
                resource: w::BindingResource::TextureView(&atlas.create_view(&Default::default())),
            }],
        });
        Ok(Self {
            device,
            queue,
            pipeline,
            atlas,
            bind,
        })
    }
    fn draw(&self, c: &mut Canvas, target: &w::Texture) {
        for (mask, data) in c.uploads.drain(..) {
            let [x, y, width, height] = mask;
            self.queue.write_texture(
                w::TexelCopyTextureInfo {
                    texture: &self.atlas,
                    mip_level: 0,
                    origin: w::Origin3d { x, y, z: 0 },
                    aspect: w::TextureAspect::All,
                },
                &data,
                w::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(width),
                    rows_per_image: None,
                },
                w::Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                },
            );
        }
        let buffer = self
            .device
            .create_buffer_init(&w::util::BufferInitDescriptor {
                label: Some("Desk scene"),
                contents: bytemuck::cast_slice(&c.quads),
                usage: w::BufferUsages::VERTEX,
            });
        let view = target.create_view(&Default::default());
        let mut encoder = self.device.create_command_encoder(&Default::default());
        {
            let mut pass = encoder.begin_render_pass(&w::RenderPassDescriptor {
                color_attachments: &[Some(w::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: w::Operations {
                        load: w::LoadOp::Clear(w::Color::BLACK),
                        store: w::StoreOp::Store,
                    },
                })],
                ..Default::default()
            });
            pass.set_pipeline(&self.pipeline);
            pass.set_bind_group(0, &self.bind, &[]);
            pass.set_vertex_buffer(0, buffer.slice(..));
            pass.draw(0..6, 0..c.quads.len() as u32);
        }
        self.queue.submit([encoder.finish()]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Desk;
    use wgpu::*;

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn render_desk() -> Result<()> {
        render_screenshots(false)
    }

    #[test]
    #[ignore = "requires a graphics adapter"]
    fn render_readme() -> Result<()> {
        render_screenshots(true)
    }

    fn render_screenshots(readme: bool) -> Result<()> {
        let instance = Instance::default();
        let adapter = Gpu::adapter(&instance, None)?;
        let format = TextureFormat::Rgba8Unorm;
        let gpu = Gpu::new(&adapter, format)?;
        let mut canvas = Canvas::new()?;
        use crate::Skin::*;
        for skin in [DarkLeather, SlateLeather, LightOak, Scholar] {
            let shots: &[_] = if readme {
                // Logical room for the overview, and denser type for the detail shots.
                match skin {
                    DarkLeather => &[(3840, 2160, 2., "readings"), (3840, 2460, 3., "drag")],
                    LightOak => &[
                        (2560, 1640, 2., "news"),
                        (2560, 1640, 2., "account"),
                        (2560, 1640, 2., "share"),
                        (2560, 1640, 2., "tables"),
                        (3840, 2160, 2., "diagram"),
                        (2880, 1800, 2., "clippings"),
                        (2880, 1800, 2., "notebook-clippings"),
                        (2880, 1800, 2., "john"),
                        (3200, 2000, 2., "white"),
                        (3840, 2460, 3., "parallel"),
                        (3840, 2160, 2., "course"),
                    ],
                    Scholar => &[(3840, 2460, 3., "sticky")],
                    SlateLeather => &[],
                }
            } else {
                &[
                    (1280, 820, 1., "desk"),
                    (1280, 820, 1., "updates"),
                    (1280, 820, 1., "writing"),
                    (1280, 820, 1., "notebook"),
                    (1280, 820, 1., "reference"),
                    (1280, 820, 1., "sticky"),
                    (1280, 820, 1., "appearance"),
                    (1280, 820, 1., "notes"),
                    (1280, 820, 1., "study"),
                    (1152, 810, 1.25, "desk"),
                    (2560, 1640, 2., "desk"),
                    (1280, 820, 1., "library"),
                    (1280, 820, 1., "discover"),
                    (1280, 820, 1., "german"),
                    (1280, 820, 1., "install"),
                    (1280, 820, 1., "forms"),
                    (1280, 820, 1., "search"),
                    (1280, 820, 1., "topics"),
                    (1280, 820, 1., "parallel"),
                    (1280, 820, 1., "marker"),
                    (1280, 820, 1., "chapters"),
                    (1280, 820, 1., "translation"),
                    (1280, 820, 1., "rights"),
                    (1280, 820, 1., "help"),
                ]
            };
            for &(width, height, scale, view) in shots {
                if std::env::var("LOS_SHOT").is_ok_and(|s| !s.split(',').any(|name| name == view)) {
                    continue;
                }
                // Leather and oak share all of the paper and control rendering.
                let menu = match view {
                    "updates" => Some(0),
                    "appearance" => Some(3),
                    "notes" => Some(4),
                    "study" => Some(1),
                    _ => None,
                };
                let notes = matches!(view, "reference" | "sticky");
                let preview = menu.is_some()
                    || notes
                    || matches!(view, "notebook" | "writing" | "readings" | "drag");
                if preview && skin != DarkLeather && view != "sticky"
                    || matches!(skin, DarkLeather | SlateLeather) && !preview && view != "desk"
                {
                    continue;
                }
                let size = Extent3d {
                    width,
                    height,
                    depth_or_array_layers: 1,
                };
                let target = gpu.device.create_texture(&TextureDescriptor {
                    label: None,
                    size,
                    mip_level_count: 1,
                    sample_count: 1,
                    dimension: TextureDimension::D2,
                    format,
                    usage: TextureUsages::RENDER_ATTACHMENT | TextureUsages::COPY_SRC,
                    view_formats: &[],
                });
                let logical = [width as f32 / scale, height as f32 / scale];
                let mut paths = vec![
                    "data/library/gallic-war.losbook".into(),
                    "data/library/gallic-war.mcdevitte.losbook".into(),
                ];
                if preview
                    || matches!(
                        view,
                        "news" | "desk" | "forms" | "library" | "search" | "topics"
                    )
                {
                    paths.push("data/library/whitaker.losbook".into());
                    paths.push("data/library/bennett.losbook".into());
                }
                if matches!(
                    view,
                    "course" | "tables" | "diagram" | "clippings" | "notebook-clippings"
                ) {
                    paths = vec!["data/library/dooge.latin.losbook".into()];
                }
                if view == "white" {
                    paths = vec!["data/library/white.losbook".into()];
                }
                if view == "john" {
                    paths = ["nestle", "berean", "dodson"]
                        .map(|s| format!("data/library/{s}.losbook").into())
                        .into();
                }
                let dir = tempfile::tempdir()?;
                let catalog = if matches!(view, "discover" | "install" | "german" | "account") {
                    crate::repository::sample(dir.path())
                } else {
                    crate::Catalog::scan(&[], &paths)
                };
                let mut desk = Desk::new(logical, Some(Desk::fresh(logical, catalog)));
                if preview || matches!(view, "desk" | "forms") {
                    let grammar = desk
                        .session
                        .windows
                        .iter_mut()
                        .find(|w| w.kind == crate::desk::Kind::Grammar)
                        .unwrap();
                    grammar.topic = (view != "forms" && !notes).then_some(19);
                }
                if view == "german" {
                    crate::desk::author_tests::german_filter_preview(&mut desk, &mut canvas);
                }
                if view == "install" {
                    desk.filter_library("Gallico");
                    desk.read_library(false);
                }
                desk.session.skin = skin;
                desk.menu = if view == "account" { Some(12) } else { menu };
                if view == "library" {
                    desk.browse();
                    if !desk.session.docs.is_empty() {
                        let browser = desk
                            .session
                            .windows
                            .last_mut()
                            .unwrap()
                            .browser
                            .as_mut()
                            .unwrap();
                        browser.visit(crate::library::Page {
                            destination: crate::library::Destination::Mine,
                            doc: Some(0),
                            ..Default::default()
                        });
                    }
                }
                if view == "news" {
                    desk.show_news();
                }
                if view == "white" {
                    crate::desk::author_tests::white_preview(&mut desk, &mut canvas);
                    crate::desk::author_tests::white_notebook(&mut desk, &mut canvas);
                }
                if view == "john" {
                    crate::desk::author_tests::john_preview(&mut desk, &mut canvas);
                }
                if view == "notebook-clippings" {
                    crate::desk::author_tests::notebook_clippings_preview(&mut desk, &mut canvas);
                }
                if view == "clippings" {
                    crate::desk::author_tests::clipping_preview(&mut desk, &mut canvas);
                }
                if view == "diagram" {
                    crate::desk::author_tests::diagram_preview(&mut desk, &mut canvas);
                }
                if view == "tables" {
                    crate::desk::author_tests::table_preview(&mut desk, &mut canvas);
                }
                if view == "course" {
                    crate::desk::author_tests::course_preview(&mut desk, &mut canvas);
                }
                if view == "readings" {
                    crate::desk::author_tests::study_preview(&mut desk, &mut canvas);
                }
                if view == "drag" {
                    crate::desk::author_tests::drag_preview(&mut desk, &mut canvas);
                }
                if view == "writing" {
                    crate::desk::author_tests::sticky_preview(&mut desk, &mut canvas);
                }
                if view == "notebook" {
                    crate::desk::author_tests::notebook_preview(&mut desk, &mut canvas);
                }
                if view == "chapters"
                    && desk
                        .session
                        .docs
                        .first()
                        .is_some_and(|d| d.source.volume().is_some())
                {
                    desk.session.windows.rotate_left(1);
                    desk.picker = Some(crate::desk::Picker {
                        book: 1,
                        ..Default::default()
                    });
                }
                if matches!(
                    view,
                    "translation"
                        | "rights"
                        | "share"
                        | "help"
                        | "parallel"
                        | "marker"
                        | "search"
                        | "topics"
                        | "reference"
                        | "sticky"
                ) {
                    use crate::Action::*;
                    let mut invoke = |d: &mut Desk, a| {
                        canvas.begin([width, height], scale);
                        d.draw(&mut canvas);
                        let r = d.hits.iter().rev().find(|h| h.action == a).unwrap().rect;
                        d.motion([r.0 + r.2 / 2., r.1 + r.3 / 2.]);
                        assert_eq!(d.hit().unwrap().action, a);
                        d.click();
                        d.release();
                    };
                    if notes {
                        for kind in [crate::desk::Kind::Dictionary, crate::desk::Kind::Grammar] {
                            let r = desk
                                .session
                                .windows
                                .iter()
                                .find(|w| w.kind == kind)
                                .unwrap()
                                .rect;
                            desk.motion([r.0 + 50., r.1 + 20.]);
                            invoke(&mut desk, Extract(0, None));
                        }
                        assert_eq!(desk.session.slips.len(), 2);
                        if view == "sticky" {
                            let r = desk.session.slips[1].rect;
                            desk.motion([r.0 + r.2 - 17., r.1 + 14.]);
                        }
                    } else if matches!(view, "search" | "topics") {
                        invoke(&mut desk, TopicSearch);
                        desk.editor.as_mut().unwrap().insert("ablative absolute");
                        if view == "topics" {
                            desk.commit(false);
                        }
                        desk.motion([0., 0.]);
                    } else if matches!(view, "parallel" | "marker") {
                        invoke(&mut desk, Library);
                        invoke(&mut desk, Shelf(0));
                        invoke(&mut desk, Parallel(0, 1));
                        desk.motion([0., 0.]);
                        if view == "marker" {
                            // Simulate a late boundary, then preview returning it to its word.
                            let doc = &mut desk.session.docs[1];
                            let start = doc.alignment().unwrap().segments[1].start;
                            let late = doc.source.text().find("The river Garonne").unwrap();
                            let word = *doc.words.iter().find(|w| w.start == start).unwrap();
                            assert!(doc.move_section(start, late));
                            canvas.begin([width, height], scale);
                            desk.draw(&mut canvas);
                            let point = |a| {
                                let r =
                                    desk.hits.iter().rev().find(|h| h.action == a).unwrap().rect;
                                [r.0 + r.2 / 2., r.1 + r.3 / 2.]
                            };
                            let (from, to) = (point(AlignSection(late)), point(Word(word)));
                            desk.motion(from);
                            desk.click();
                            desk.motion(to);
                            assert!(desk.moving_marker());
                        }
                    } else {
                        invoke(&mut desk, Menu(0));
                        invoke(&mut desk, Translate(0));
                        desk.editor.as_mut().unwrap().insert("Deutsch");
                        if view == "share" {
                            invoke(&mut desk, BookTab(3));
                        } else if view == "rights" {
                            invoke(&mut desk, BookTab(2));
                        } else {
                            invoke(&mut desk, Save);
                            invoke(&mut desk, Passage(0));
                            if view == "help" {
                                desk.show_help = true;
                            }
                        }
                    }
                }
                if readme {
                    crate::desk::author_tests::arrange_readme(&mut desk, view);
                }
                canvas.begin([width, height], scale);
                desk.draw(&mut canvas);
                if view == "help" {
                    let r = desk
                        .hits
                        .iter()
                        .find(|h| h.action == crate::Action::SaveNext)
                        .unwrap()
                        .rect;
                    desk.motion([r.0 + r.2 / 2., r.1 + r.3 / 2.]);
                    canvas.begin([width, height], scale);
                    desk.draw(&mut canvas);
                }
                gpu.draw(&mut canvas, &target);
                let buf = gpu.device.create_buffer(&BufferDescriptor {
                    label: None,
                    size: (width * height * 4) as u64,
                    usage: BufferUsages::COPY_DST | BufferUsages::MAP_READ,
                    mapped_at_creation: false,
                });
                let mut encoder = gpu.device.create_command_encoder(&Default::default());
                encoder.copy_texture_to_buffer(
                    target.as_image_copy(),
                    TexelCopyBufferInfo {
                        buffer: &buf,
                        layout: TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(width * 4),
                            rows_per_image: None,
                        },
                    },
                    size,
                );
                gpu.queue.submit([encoder.finish()]);
                buf.slice(..).map_async(MapMode::Read, |r| r.unwrap());
                gpu.device.poll(PollType::wait_indefinitely())?;
                let pixels = buf.slice(..).get_mapped_range()?;
                assert!(pixels.as_chunks::<4>().0.iter().any(|p| p[0] < 60));

                // Capture the website's close-ups from the same live frames as the Desk.
                if readme {
                    let capture = |name: &str, x: u32, y: u32, w: u32, h: u32| -> Result<()> {
                        let file = std::fs::File::create(format!("target/widget-{name}.png"))?;
                        let mut png = png::Encoder::new(std::io::BufWriter::new(file), w, h);
                        png.set_color(png::ColorType::Rgba);
                        let mut frame = Vec::with_capacity((w * h * 4) as usize);
                        for row in y..y + h {
                            let offset = ((row * width + x) * 4) as usize;
                            frame.extend_from_slice(&pixels[offset..offset + (w * 4) as usize]);
                        }
                        png.write_header()?.write_image_data(&frame)?;
                        Ok(())
                    };
                    match view {
                        "white" => capture("script", 2258, 88, 942, 1846)?,
                        "readings" => capture("notebook", 1378, 108, 1340, 1470)?,
                        "clippings" => {
                            capture("sticky", 1924, 748, 954, 1014)?;
                            capture("references", 1082, 118, 850, 1560)?;
                        }
                        "parallel" => capture("parallel", 0, 120, 3840, 1368)?,
                        _ => (),
                    }
                }

                let path = if readme {
                    let name = match view {
                        "readings" => "caesar-desk",
                        "drag" => "drag-reference",
                        "sticky" => "sticky-scholar",
                        _ => view,
                    };
                    format!("target/{name}.png")
                } else {
                    format!("target/{view}-{skin:?}-{width}.png")
                };
                let file = std::fs::File::create(path)?;
                let mut png = png::Encoder::new(std::io::BufWriter::new(file), width, height);
                png.set_color(png::ColorType::Rgba);
                png.write_header()?.write_image_data(&pixels)?;
            }
        }
        Ok(())
    }
}
