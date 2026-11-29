use bevy_custom_render_phase_practice::*;

// 公式example specialized_mesh_pipelineを参照

#[derive(Resource)]
struct StencilPipeline {
    mesh_pipeline: MeshPipeline,
    shader_handle: Handle<Shader>,
}

fn init_stencil_pipeline(
    mut commands: Commands,
    mesh_pipeline: Res<MeshPipeline>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(
        StencilPipeline {
            mesh_pipeline: mesh_pipeline.clone(),
            shader_handle: asset_server.load(SHADER_ASSET_PATH),
        }
    );
}

impl SpecializaedMeshPipeline for StencilPipeline {
    type Key = MeshPipelineKey;
    
    fn specialize(
        &self,
        key: self::key,
        layout: &MeshVertexBufferLayoutRef,

    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {
        let mut shader_defs = Vec::new();
        let mut vertex_attributes = Vec::new();

        // メッシュの位置データのみを取得する
        // この公式例ではメッシュの位置情報のみを使用
        if layout.0.contaions(Mesh::ATTRIBUTE_POSITION) {

            if layout
                .0
                .get_attribute_compression()
                .contaions(MeshAttributeCompressionFlags::COMPRESS_POSITION) {
                    shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into());
                }

            // シェーダーのlocation(0)にPOSITION属性を配置する
            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));

        // 頂点属性リストからVertexBufferLayoutを生成する
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;
        

    }
}