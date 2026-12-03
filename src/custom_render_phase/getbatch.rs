use bevy_custom_render_phase_practice::*;

use super::descriptor::StencilPipeline;

// バッチデータ取得トレイト
impl GetBatchData for StencilPipeline {
    type Param = (SRes<RenderMeshInstances>, SRes<MeshAllocator>);

    // バッチセットデータにAssetId<Mesh>を配置して、異なるメッシュアイテムを描画するのを防ぐ
    type BatchSetCompareData = AssetId<Mesh>;
    type BatchCompareData = ();
    type BufferData = MeshUniform;

    fn get_batch_data(
        (mesh_instances, mesh_allocator): &SystemParamItem<Self::Param>,
        (_entity, main_entity): (Entity, MainEntity),
    
    ) -> Option <(
        Self::BufferData,
        Option<(Self::BatchSetCompareData, Self::BatchCompareData)>,
    )> {
        let RenderMeshInstances::CpuBuilding(ref mesh_instances) = **mesh_instances else {
            error!(
                "`get_batch_data` should never be called in GPU mesh uniform building mode"
            );
            return None;
        };

        let mesh_instance = mesh_instances.get(&main_entity)?;
        let first_vertex_index = 
            match mesh_allocator.mesh_vertex_slice(&mesh_instance.mesh_asset_id()) {
                Some(mesh_vertex_slice) => mesh_vertex_slice.range.start,
                None => 0,
            };

        let metadata_index = mesh_allocator
            .mesh_metadata_slice(&mesh_instance.mesh_asset_id())
            .map(|mesh_metadata_slice| mesh_metadata_slice.range.start);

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
    type BufferInputData = MeshInputUniform;

    fn get_index_and_compare_data(
        (mesh_instances, _): &SystemParamItem<Self::Param>, 
        main_entity: MainEntity,
    ) -> Option <(

        NonMaxU32,
        Option<(Self::BatchSetCompareData, Self::BatchCompareData)>,
   
    )> {
        let RenderMeshInstances::GpuBuilding(ref mesh_instances) = **mesh_instances else {
            error!(
                "`get_index_and_compare_data` should never be called in CPU mesh uniform building mode"
            );
            return None;
        };

        let mesh_instance = mesh_instances.get(&main_entity)?;

        Some (
            (
                NonMaxU32::new(mesh_instance.gpu_specific.current_uniform_index())?,
                mesh_instance
                    .should_batch()
                    .then_some((mesh_instance.mesh_asset_id(), ())),
            )
        )
    }

    fn get_binned_batch_data(
        (mesh_instances, mesh_allocator): &SystemParamItem<Self::Param>, main_entity: MainEntity,
    ) -> Option<Self::BufferData> {

        let RenderMeshInstances::CpuBuilding(ref mesh_instances) = **mesh_instances else {
            error!(
                "`get_binned_batch_data` should never be called in GPU mesh uniform building mode"
            );
            return None;
        };
        
        let mesh_instance = mesh_instances.get(&main_entity)?;
        
        let first_vertex_index = 
            match mesh_allocator.mesh_vertex_slice(&mesh_instance.mesh_asset_id()) {
                Some(mesh_vertex_slice) => mesh_vertex_slice.range.start,
                None => 0,
            };

        let metadata_index = mesh_allocator
            .mesh_metadata_slice(&mesh_instance.mesh_asset_id())
            .map(|mesh_metadata_slice| mesh_metadata_slice.range.start);

        Some(MeshUniform::new(
            &mesh_instance.transforms,
            first_vertex_index,
            mesh_instance.material_bindings_index().slot,
            None,
            None,
            None,
            Some(mesh_instance.tag()),
            metadata_index,
        )
        )
    }

    fn write_batch_indirect_parameters_metadata(
        indexed: bool, 
        base_output_index: u32,
        batch_set_index: Option<NonMaxU32>,
        indirect_parameters_buffers: &mut UntypedPhaseIndirectParametersBuffers,
        indirect_parameters_offset: u32,
    ) {
        let indirect_parameters = IndirectParametersMetadata {
            base_output_index,
            batch_set_index: match batch_set_index {
                None => !0,
                Some(batch_set_index) => u32::from(batch_set_index),
            },

            mesh_index: 0,
            early_instance_count: 0,
            late_instance_count: 0,

        };

        if indexed {
            indirect_parameters_buffers
                .indexed
                .set(indirect_parameters_offset, indirect_parameters);

        } else {
            indirect_parameters_buffers
                .non_indexed
                .set(indirect_parameters_offset, indirect_parameters);
        }
    }

    fn get_binned_index(
        _param: &SystemParamItem<Self::Param>,
        _query_item: MainEntity,

    ) -> Option<NonMaxU32> {
        None
    }
    
}