//! Software-GPU plumbing for the offscreen render: pick the CPU Vulkan adapter (lavapipe) so the
//! output does not depend on the host's graphics hardware, draw egui output into a texture and
//! read it back.

use eframe::egui::{self, epaint::ClippedPrimitive};
use eframe::egui_wgpu::{Renderer, RendererOptions, ScreenDescriptor, WgpuSetup};
use eframe::wgpu;

use super::image::Image;
use crate::Error;

const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

pub struct Gpu {
    device: wgpu::Device,
    queue: wgpu::Queue,
    renderer: Renderer,
}

fn fail(what: &str, e: impl std::fmt::Display) -> Error {
    Error::Window(format!("offscreen {what}: {e}"))
}

impl Gpu {
    pub fn software() -> Result<Self, Error> {
        pollster::block_on(async {
            let instance = WgpuSetup::without_display_handle().new_instance().await;
            let adapters = instance.enumerate_adapters(wgpu::Backends::VULKAN).await;
            let adapter = adapters
                .into_iter()
                .find(|a| a.get_info().device_type == wgpu::DeviceType::Cpu)
                .ok_or_else(|| {
                    fail(
                        "adapter",
                        "no software Vulkan adapter (install mesa lavapipe, or use the dev shell)",
                    )
                })?;
            let (device, queue) = adapter
                .request_device(&wgpu::DeviceDescriptor::default())
                .await
                .map_err(|e| fail("device", e))?;
            let renderer = Renderer::new(&device, FORMAT, RendererOptions::PREDICTABLE);
            Ok(Self {
                device,
                queue,
                renderer,
            })
        })
    }

    pub fn apply_textures(&mut self, delta: &egui::TexturesDelta) {
        for (id, deltas) in &delta.set {
            for d in deltas {
                self.renderer
                    .update_texture(&self.device, &self.queue, *id, d);
            }
        }
    }

    pub fn draw(&mut self, jobs: &[ClippedPrimitive], size: (u32, u32), ppp: f32) -> Image {
        let (w, h) = size;
        let desc = ScreenDescriptor {
            size_in_pixels: [w, h],
            pixels_per_point: ppp,
        };
        let target = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("pulse-offscreen"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: FORMAT,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        let view = target.create_view(&wgpu::TextureViewDescriptor::default());
        let row = (w * 4).next_multiple_of(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT);
        let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("pulse-readback"),
            size: u64::from(row) * u64::from(h),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut enc = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let extra = self
            .renderer
            .update_buffers(&self.device, &self.queue, &mut enc, jobs, &desc);
        {
            let mut pass = enc
                .begin_render_pass(&wgpu::RenderPassDescriptor {
                    color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                        view: &view,
                        depth_slice: None,
                        resolve_target: None,
                        ops: wgpu::Operations {
                            load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                            store: wgpu::StoreOp::Store,
                        },
                    })],
                    ..Default::default()
                })
                .forget_lifetime();
            self.renderer.render(&mut pass, jobs, &desc);
        }
        enc.copy_texture_to_buffer(
            target.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buf,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
        self.queue
            .submit(extra.into_iter().chain(Some(enc.finish())));
        buf.slice(..)
            .map_async(wgpu::MapMode::Read, |r| r.expect("readback buffer maps"));
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .expect("gpu finishes");
        let mapped = buf
            .slice(..)
            .get_mapped_range()
            .expect("readback range maps");
        let mut rgba = Vec::with_capacity((w * h * 4) as usize);
        for y in 0..h as usize {
            let start = y * row as usize;
            rgba.extend_from_slice(&mapped[start..start + (w * 4) as usize]);
        }
        Image {
            width: w,
            height: h,
            rgba,
        }
    }
}
