use super::Renderer;
use crate::world::mesh::BlockVertex;

impl Renderer {
    pub fn set_player_skin(&mut self, rgba: &[u8]) -> Result<(), &'static str> {
        if rgba.len() != 64 * 64 * 4 {
            return Err("skin must decode to exactly 64×64 RGBA pixels");
        }
        self.queue.write_texture(
            wgpu::ImageCopyTexture {
                texture: &self.texture_array,
                mip_level: 0,
                origin: wgpu::Origin3d {
                    x: 0,
                    y: 0,
                    z: crate::world::block::TILE_COUNT,
                },
                aspect: wgpu::TextureAspect::All,
            },
            rgba,
            wgpu::ImageDataLayout {
                offset: 0,
                bytes_per_row: Some(64 * 4),
                rows_per_image: Some(64),
            },
            wgpu::Extent3d {
                width: 64,
                height: 64,
                depth_or_array_layers: 1,
            },
        );
        let preview = compose_skin_preview(rgba);
        let image = egui::ColorImage::from_rgba_unmultiplied([16, 32], &preview);
        self.skin_preview = Some(self.egui_ctx.load_texture(
            "player-skin-preview",
            image,
            egui::TextureOptions::NEAREST,
        ));
        Ok(())
    }

    pub fn upload_entities(&mut self, verts: &[BlockVertex], idxs: &[u32]) {
        if verts.is_empty() || idxs.is_empty() {
            self.entity_index_count = 0;
            return;
        }
        let vertex_bytes = std::mem::size_of_val(verts) as u64;
        let index_bytes = std::mem::size_of_val(idxs) as u64;
        if vertex_bytes > self.entity_vcap {
            self.entity_vcap = vertex_bytes.next_power_of_two();
            self.entity_vbuf = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("persistent entity vertices"),
                size: self.entity_vcap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if index_bytes > self.entity_icap {
            self.entity_icap = index_bytes.next_power_of_two();
            self.entity_ibuf = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("persistent entity indices"),
                size: self.entity_icap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        self.queue.write_buffer(
            self.entity_vbuf.as_ref().unwrap(),
            0,
            bytemuck::cast_slice(verts),
        );
        self.queue.write_buffer(
            self.entity_ibuf.as_ref().unwrap(),
            0,
            bytemuck::cast_slice(idxs),
        );
        self.entity_index_count = idxs.len() as u32;
    }

    pub fn upload_chunks(&mut self, verts: &[BlockVertex], idxs: &[u32]) {
        if verts.is_empty() || idxs.is_empty() {
            self.chunk_index_count = 0;
            return;
        }
        let vertex_bytes = std::mem::size_of_val(verts) as u64;
        let index_bytes = std::mem::size_of_val(idxs) as u64;
        if vertex_bytes > self.chunk_vcap {
            self.chunk_vcap = vertex_bytes.next_power_of_two();
            self.chunk_vbuf = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("persistent chunk vbuf"),
                size: self.chunk_vcap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if index_bytes > self.chunk_icap {
            self.chunk_icap = index_bytes.next_power_of_two();
            self.chunk_ibuf = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("persistent chunk ibuf"),
                size: self.chunk_icap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        self.queue.write_buffer(
            self.chunk_vbuf.as_ref().unwrap(),
            0,
            bytemuck::cast_slice(verts),
        );
        self.queue.write_buffer(
            self.chunk_ibuf.as_ref().unwrap(),
            0,
            bytemuck::cast_slice(idxs),
        );
        self.chunk_index_count = idxs.len() as u32;
    }

    pub fn upload_water(&mut self, verts: &[BlockVertex], idxs: &[u32]) {
        if verts.is_empty() || idxs.is_empty() {
            self.water_index_count = 0;
            return;
        }
        let vertex_bytes = std::mem::size_of_val(verts) as u64;
        let index_bytes = std::mem::size_of_val(idxs) as u64;
        if vertex_bytes > self.water_vcap {
            self.water_vcap = vertex_bytes.next_power_of_two();
            self.water_vbuf = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("persistent water vbuf"),
                size: self.water_vcap,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        if index_bytes > self.water_icap {
            self.water_icap = index_bytes.next_power_of_two();
            self.water_ibuf = Some(self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("persistent water ibuf"),
                size: self.water_icap,
                usage: wgpu::BufferUsages::INDEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            }));
        }
        self.queue.write_buffer(
            self.water_vbuf.as_ref().unwrap(),
            0,
            bytemuck::cast_slice(verts),
        );
        self.queue.write_buffer(
            self.water_ibuf.as_ref().unwrap(),
            0,
            bytemuck::cast_slice(idxs),
        );
        self.water_index_count = idxs.len() as u32;
    }
}

fn compose_skin_preview(skin: &[u8]) -> Vec<u8> {
    let mut preview = vec![0; 16 * 32 * 4];
    for (source_x, source_y, width, height, dest_x, dest_y) in [
        (8, 8, 8, 8, 4, 0),
        (20, 20, 8, 12, 4, 8),
        (44, 20, 4, 12, 0, 8),
        (36, 52, 4, 12, 12, 8),
        (4, 20, 4, 12, 4, 20),
        (20, 52, 4, 12, 8, 20),
    ] {
        for y in 0..height {
            for x in 0..width {
                let src = ((source_y + y) * 64 + source_x + x) * 4;
                let dst = ((dest_y + y) * 16 + dest_x + x) * 4;
                preview[dst..dst + 4].copy_from_slice(&skin[src..src + 4]);
            }
        }
    }
    preview
}
