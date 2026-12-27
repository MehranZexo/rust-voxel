use crate::engine::renderer::Renderer;
use crate::world::chunk::CHUNK_SIZE;
use crate::world::World;
use glam::Vec3;

/// Rebuild the persistent opaque and transparent buffers from all loaded chunk meshes.
pub fn upload_world_meshes(world: &World, camera_position: Vec3, renderer: &mut Renderer) {
    let mesh_chunks = world.mesh_coordinates();
    let chunk_count = mesh_chunks.len();
    let mut all_verts = Vec::new();
    let mut all_idxs = Vec::new();
    let mut water_verts = Vec::new();
    let mut water_idxs = Vec::new();

    for &(cx, cz) in &mesh_chunks {
        if let Some(mesh) = world.get_mesh(cx, cz) {
            let base = all_verts.len() as u32;
            all_verts.extend_from_slice(&mesh.verts);
            all_idxs.extend(mesh.idxs.iter().map(|index| index + base));
        }
    }

    let mut water_order = mesh_chunks;
    water_order.sort_by(|a, b| {
        let distance = |&(cx, cz): &(i32, i32)| {
            Vec3::new(
                (cx as f32 + 0.5) * CHUNK_SIZE as f32,
                8.0,
                (cz as f32 + 0.5) * CHUNK_SIZE as f32,
            )
            .distance_squared(camera_position)
        };
        distance(b).total_cmp(&distance(a))
    });
    for (cx, cz) in water_order {
        if let Some(mesh) = world.get_mesh(cx, cz) {
            let base = water_verts.len() as u32;
            water_verts.extend_from_slice(&mesh.water_verts);
            water_idxs.extend(mesh.water_idxs.iter().map(|index| index + base));
        }
    }

    tracing::trace!(
        chunks = chunk_count,
        opaque_vertices = all_verts.len(),
        opaque_triangles = all_idxs.len() / 3,
        water_vertices = water_verts.len(),
        "uploading world meshes"
    );
    renderer.upload_chunks(&all_verts, &all_idxs);
    renderer.upload_water(&water_verts, &water_idxs);
}
