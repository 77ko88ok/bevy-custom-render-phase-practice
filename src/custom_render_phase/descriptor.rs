use bevy_custom_render_phase_practice::*;

use crate::custom_render_phase::SHADER_ASSET_PATH;

// 公式example specialized_mesh_pipelineを参照

#[derive(Resource)]
pub struct StencilPipeline {
    mesh_pipeline: MeshPipeline,
    shader_handle: Handle<Shader>,
}

pub fn init_stencil_pipeline(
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

impl SpecializedMeshPipeline for StencilPipeline {
    type Key = MeshPipelineKey;
    
    fn specialize(
        &self,
        key: Self::Key,
        layout: &MeshVertexBufferLayoutRef,

    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {
        let mut shader_defs = Vec::new();
        let mut vertex_attributes = Vec::new();

        // メッシュの位置データのみを取得する
        // この公式例ではメッシュの位置情報のみを使用
        if layout.0.contains(Mesh::ATTRIBUTE_POSITION) {

            // 圧縮頂点があれば拾う
            if layout
                .0
                .get_attribute_compression()
                .contains(MeshAttributeCompressionFlags::COMPRESS_POSITION)
            {
                shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into());
            }

            // シェーダーのlocation(0)にPOSITION属性を配置する
            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));
        }

        // 頂点属性リストからVertexBufferLayoutを生成する
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;
        let view_layout = self.mesh_pipeline.get_view_layout(MeshPipelineViewLayoutKey::from(key));
        
        Ok(RenderPipelineDescriptor {
            
            label: Some("Specialized Mesh Pipeline".into()),
            
            // デフォルトのメッシュパイプラインを再利用する（同じバインドグループを使用する）

            layout: vec![
                view_layout.main_layout, // binding group 0: view uniform
                view_layout.empty_layout, // binding group 1: empty
                self.mesh_pipeline.mesh_layouts.model_only.clone(), // binding group 2: mesh uniform
            ],

            // 頂点シェーダーの設定
            vertex: VertexState {
                shader: self.shader_handle.clone(),
                shader_defs: shader_defs.clone(),
                buffers: vec![vertex_buffer_layout],
                ..default()
            },

            // フラグメントシェーダーの設定
            fragment: Some(FragmentState {
                shader: self.shader_handle.clone(),
                shader_defs,
                targets: vec![Some(ColorTargetState {
                    format: key.target_format(),
                    blend: None,
                    write_mask: ColorWrites::ALL,
                }
                )
                ],
                ..default()
            }
            ),

            // プリミティブ設定
            // カリングモードを裏面カリングバックに設定
            primitive: PrimitiveState {
                topology: key.primitive_topology(),
                strip_index_format: key.strip_index_format(),
                cull_mode: Some(Face::Back),
                ..default()
            },

            // MSAA用パイプライン特殊化を省略？
            ..default()

        }
        )

    }
}