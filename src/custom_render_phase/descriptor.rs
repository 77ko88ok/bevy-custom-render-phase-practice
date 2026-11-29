use bevy_custom_render_phase_practice::*;

// 公式example specialized_mesh_pipelineを参照

#[derive(Resource)]
struct StencilPipeline {
    mesh_pipeline: MeshPipeline,
    shader_handle: Handle<Shader>
}


impl Specializaed