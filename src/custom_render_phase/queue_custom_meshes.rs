use bevy_custom_render_phase_practice::*;

use crate::custom_render_phase::DrawStencil;

use super::descriptor::StencilPipeline;
use super::phase_item::{
    Stencil3d,
    DrawMesh3dStencil,
};

// materialのロード官僚町などで特殊化を保留しているメッシュキューを保持する構造体
// PendingQueues参照
#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomMeshQueues(pub PendingQueues);


// フェーズにどのメッシュを追加するかを決めて、キューに登録するシステム
// ここが肝らしい

pub fn queue_custom_meshes(
    custom_draw_functions: Res<DrawFunctions<Stencil3d>>,
    mut pipelines: ResMut<SpecializedMeshPipelines<StencilPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    custom_draw_pipeline: Res<StencilPipeline>,
    render_meshes: Res<RenderAssets<RenderMesh>>,
    render_mesh_instances: Res<RenderMeshInstances>,
    maybe_batched_instance_buffers: Option<Res<BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>,>,
    mut custom_render_phases: ResMut<ViewSortedRenderPhases<Stencil3d>>,
    mut views: Query<(&ExtractedView, &RenderVisibleEntities)>,
    view_key_cache: Res<ViewKeyCache>,
    dirty_specializations: Res<DirtySpecializations>,
    mut pending_custom_mesh_queues: ResMut<PendingCustomMeshQueues>,
    has_marker: Query<(), With<DrawStencil>>,
    mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>,
) {
    for (view, visible_entities) in &mut views {
        let Some(custom_phase) = custom_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };

        let draw_custom = custom_draw_functions.read().id::<DrawMesh3dStencil>();

        let Some(&view_key) = view_key_cache.get(&view.retained_view_entity) else {
            continue;
        };

        // デフォルトのmesh3dフィルターを再利用
        let Some(render_visible_mesh_entities) = visible_entities.get::<Mesh3d>() else{
            continue;
        };

        let view_pending_custom_mesh_queues = pending_custom_mesh_queues.prepare_for_new_frame(view.retained_view_entity);

        // 再特殊化が必要なメッシュと削除されたメッシュをフェーズから除外
        for &main_entity in dirty_specializations.iter_to_dequeue(view.retained_view_entity, render_visible_mesh_entities) {
            custom_phase.remove(Entity::PLACEHOLDER, main_entity);
        }

        // queueに含めるメッシュの処理
        for (render_entity, visible_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_mesh_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            // マーカーコンポーネントDrawStencilが付与されているメッシュのエンティティのみをキューに追加する
            if has_marker.get(*render_entity).is_err() {
                continue;
            }

            let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(*visible_entity) else {
                // meshがロードされてない場合には保留
                // メッシュを取得できなかった際に保留中のキューリストに追加してスキップ
                view_pending_custom_mesh_queues
                    .current_frame
                    .insert((*render_entity, *visible_entity));
                continue;
            };

            let Some(mesh) = render_meshes.get(mesh_instance.mesh_asset_id()) else {
                continue;
            };

            let mut mesh_key = view_key;
            mesh_key |= MeshPipelineKey::from_primitive_topology_and_strip_index(
                mesh.primitive_topology(),
                mesh.index_format(),
            );

            // パイプラインキャッシュから特殊化パイプラインIDを取得
            let pipeline_id = pipelines.specialize(
                &pipeline_cache,
                &custom_draw_pipeline,
                mesh_key,
                &mesh.layout,
            );

            let pipeline_id = match pipeline_id {
                Ok(id) => id,
                Err(err) => {
                    error!("{}", err);
                    continue;
                }
            };

            // phase item (Stencil3d)を構築してカスタムレンダーフェーズに追加
            // phase itemを作成して、フェーズに追加するすべてのデータがそろう
            custom_phase.add_retained(
                Stencil3d {
                    sorting_info: TransparentSortingInfo3d::Sorted {
                        mesh_center: pbr::get_mesh_instance_world_from_local(
                            *visible_entity,
                            mesh_instance.current_uniform_index,
                            &render_mesh_instances,
                            maybe_batched_instance_buffers.as_deref(),
                        )
                        .transform_point3(
                            render_meshes
                                .get(mesh_instance.mesh_asset_id())
                                .unwrap()
                                .aabb_center,
                        ),
                        depth_bias: 0.0,
                    },
                    distance: FloatOrd(0.0),
                    entity: (Entity::PLACEHOLDER, *visible_entity),
                    pipeline: pipeline_id,
                    draw_function: draw_custom,
                    batch_range: 0..1,
                    extra_index: PhaseItemExtraIndex::None,
                    indexed: mesh.indexed(),
                }
            );

        }

    }
}