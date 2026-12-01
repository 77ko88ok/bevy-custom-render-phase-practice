use bevy_custom_render_phase_practice::*;

// バッチデータ取得トレイト
impl GetBatchData for StencilPipeline {
    type Param = (SRes<RenderMeshInstance>, SRes<MeshAllocator>);

    // バッチセットデータにAssetId<Mesh>を配置して、異なるメッシュアイテムを描画するのを防ぐ
    type BatchSetCompareData = AssetId<Mesh>;
    type BatchCompareData = ();
    type BufferData = MeshUniform;

    fn get_batch_data(
        (mesh_instance, mesh_allocator): &SystemParamItem<Self::Param>,
        (_entity, main_entity): (Entity, MainEntity),
    
    ) -> Option <(
        Self::BufferData,
        Option<(Self::BatchSetCompareData, Self::BatchCompareData)>,
    )> {
        let RenderMeshInstances::CpuBuilding{ref mesh_instances} = **mesh_instances else {
            error!(
                "`get_batch_data` should never be called in GPU mesh uniform building mode"
            );
            return None;
        };

        let mesh_instance = mesh_instances.get(&main_entity)?;
        let first_vertex_index = match mesh_allocator.mesh_vertex_slice(&mesh_instance.mesh_asset_id()) {
            Some(mesh_vertex_slice) => mesh_vertex_slice.range.start,
            None => 0,
        };

        let metadata_index = mesh_allocator
            .mesh_metadata_slice(&mesh_instance.mesh_asset_id())
            .map(|mesh_metadata_slice)| mesh_metadata_slice.range.start);

        let mesh_uniform = MeshUniform::new(
            &mesh_instance.transforms,
            first_vertex_index,
            mesh_instance.material_bindings_index().slot,
            None,
            None,
            None,
            Some(mesh_instance.tag()),
            metadata_index,
        );
        
        Some((mesh_uniform, None))

    }
    
}

// フルバッチデータのトレイト
impl GetFullBatchData for StencilPipeline {


    
}