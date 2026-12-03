import bevy_pbr::render::{
    mesh_functions,
    view_transformations,
};
import bevy_render::utils::decompress_vertex_position;

struct Vertex {
    @builtin(instance_index) instance_index: u32,

    @if(VERTEX_POSITIONS_COMPRESSED)
    @location(0) compressed_position: vec4<f32>,
    @else
    @location(0) position: vec3<f32>,
};

struct VertexOutput {
    @builtin(position) clip_position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
};

@vertex
fn vertex(vertex: Vertex) -> VertexOutput {
    var out: VertexOutput;

    var world_from_local = mesh_functions::get_world_from_local(vertex.instance_index);

@if(VERTEX_POSITIONS_COMPRESSED) {
    let mesh_metadata = mesh_functions::get_metadata(vertex.instance_index);
    let vertex_position = decompress_vertex_position(
        vertex.compressed_position,
        mesh_metadata.aabb_center,
        mesh_metadata.aabb_half_extents
    );
}
@else {
    let vertex_position = vertex.position;
}

    out.world_position = mesh_functions::mesh_position_local_to_world(world_from_local, vec4(vertex_position, 1.0));

    out.clip_position = view_transformations::position_world_to_clip(out.world_position.xyz);
    
    return out;
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    return vec4(1.0, 0.0, 0.0, 1.0);
}