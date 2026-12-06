use bevy_custom_render_phase_practice::*;

use crate::custom_render_phase::DrawStencil;

use super::descriptor_annotated::StencilPipeline;
use super::phase_item_annotated::{
    Stencil3d,
    DrawMesh3dStencil,
};

// ============================================================================
// queue_custom_meshes_annotated.rs
// made by neotron 3.5 super VL
//
// Bevy 0.20 対応。フェーズにどのメッシュを追加するかを決定・キューイング
// するシステム `queue_custom_meshes` を注釈付きで解説したファイルです。
//
// このファイルは `src/custom_render_phase/queue_custom_meshes.rs` と同じ階層に
// 配置します。元のファイルを直接編集せず、学習・比較用の参考実装
// として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール
// (`src/custom_render_phase.rs`) に `mod queue_custom_meshes_annotated;` を
// 追加し、`mod queue_custom_meshes;` を削除（またはコメントアウト）して
// 重複定義を避け、`use` 文も `queue_custom_meshes_annotated` 経由に
// 差し替えてください。
//
// ============================================================================

// ----------------------------------------------------------------------------
// 概要
//
// `queue_custom_meshes` は `RenderSystems::QueueMeshes` で実行されるシステムです。
// ビューごとに可視メッシュを走査し、`DrawStencil` マーカーを持つメッシュのみを
// カスタムレンダーフェーズ `ViewSortedRenderPhases<Stencil3d>` に登録します。
//
// このシステムの主な責務:
//   1. `DirtySpecializations` を用いて、変更のあった（再特殊化が必要な）メッシュを
//      効率的に抽出し、フェーズから削除／再登録する。
//   2. `pipelines.specialize(...)` でメッシュごとのレンダーパイプラインIDを取得する。
//   3. `Stencil3d` フェーズアイテムを構築し、`custom_phase.add_retained(...)` で登録する。
//   4. メッシュアセットが未ロードの場合は `PendingCustomMeshQueues` に保留し、次フレームへ持ち越す。

// materialのロードが未完了などで特殊化を保留しているメッシュキューを保持する構造体
// PendingQueues参照
#[derive(Default, Deref, DerefMut, Resource)]
pub struct PendingCustomMeshQueues(pub PendingQueues);

/// フェーズにどのメッシュを追加するかを決めて、キューに登録するシステム。
///
/// ここがカスタムレンダーフェーズの「肝」です。`RenderSystems::QueueMeshes`
/// セットに属し、毎フレームの描画対象決定を担います。
pub fn queue_custom_meshes(
    // 描画関数リソース。`DrawFunctions<Stencil3d>` は `Stencil3d` 用のすべての
    // 描画関数（`DrawMesh3dStencil` 等）を読み書きロックの下に保持します。
    // `read()` で読み取りガードを取得し、`id::<DrawMesh3dStencil>()` で
    // 描画関数IDを取得します。
    custom_draw_functions: Res<DrawFunctions<Stencil3d>>,
    // 特殊化パイプラインキャッシュの変更可能リソース。
    // `SpecializedMeshPipelines<StencilPipeline>` は、メッシュキーと頂点レイアウトに
    // 応じた `CachedRenderPipelineId` をキャッシュし、`specialize()` で取得します。
    mut pipelines: ResMut<SpecializedMeshPipelines<StencilPipeline>>,
    // パイプラインキャッシュ。GPUレンダーパイプラインの作成・管理状態を保持。
    pipeline_cache: Res<PipelineCache>,
    // カスタム描画パイプラインリソース。`SpecializedMeshPipeline` の実装対象。
    custom_draw_pipeline: Res<StencilPipeline>,
    // レンダーメッシュアセット。`RenderMesh`（頂点バッファ・インデックスバッファ等の
    // GPUリソース）を `Handle<Mesh>` キーで保持。
    render_meshes: Res<RenderAssets<RenderMesh>>,
    // レンダーメッシュインスタンス。メッシュインスタンスの変換行列等を保持。
    render_mesh_instances: Res<RenderMeshInstances>,
    // バッチインスタンスバッファ（オプション）。GPUプレプロセッシング有効時に
    // `Some` となり、インスタンスト変換データをバッファに格納します。
    maybe_batched_instance_buffers: Option<Res<BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>,>,
    // カスタムレンダーフェーズ（変更可能）。`ViewSortedRenderPhases<Stencil3d>` は
    // `HashMap<RetainedViewEntity, SortedRenderPhase<Stencil3d>>` であり、
    // `get_mut(&retained_view_entity)` でビューごとのフェーズを取得します。
    mut custom_render_phases: ResMut<ViewSortedRenderPhases<Stencil3d>>,
    // ビューごとの可視エンティティクエリ。
    // `(&ExtractedView, &RenderVisibleEntities)` で、現在のビューとそのビューから
    // 見えるエンティティ（`Mesh3d` フィルター付き）を取得します。
    mut views: Query<(&ExtractedView, &RenderVisibleEntities)>,
    // ビューキャッシュ。`retained_view_entity` から `MeshPipelineKey` を引き、
    // パイプライン特殊化用のキーを取得します。
    view_key_cache: Res<ViewKeyCache>,
    // 再特殊化が必要なメッシュの状態。
    // `DirtySpecializations` は、メッシュやマテリアルの変更によりパイプラインを
    // 再特殊化する必要があるエンティティを追跡し、`iter_to_dequeue` / `iter_to_queue`
    // で効率的に列挙します。
    dirty_specializations: Res<DirtySpecializations>,
    // 未ロードメッシュの保留キュー。
    // アセットロード未完了のエンティティを一時保持し、次フレームで再キューイング
    // するためのリソースです。
    mut pending_custom_mesh_queues: ResMut<PendingCustomMeshQueues>,
    // `DrawStencil` マーカーコンポーネントを持つエンティティのクエリ。
    // `Query<(), With<DrawStencil>>` は、マーカーの有無のみを判定します。
    has_marker: Query<(), With<DrawStencil>>,
    // 今回の反復でキューイング済みのエンティティを追跡するスクラッチ領域。
    // `Local<MainEntityHashSet>` により、重複キューイングを防ぎます。
    mut mesh_instances_queued_this_iteration_scratch_space: Local<MainEntityHashSet>,
) {
    // すべてのビューに対して処理を行います。
    for (view, visible_entities) in &mut views {
        // このビューに対応するカスタムフェーズを取得。存在しない場合はスキップ。
        let Some(custom_phase) = custom_render_phases.get_mut(&view.retained_view_entity) else {
            continue;
        };

        // `DrawMesh3dStencil` 描画関数の ID を取得。
        // `DrawFunctions::read()` で読み取りガードを取得し、`id::<T>()` で
        // 登録済みの描画関数IDを引きます（未登録の場合はパニックする可能性があるため、
        // 事前に `add_render_command::<Stencil3d, DrawMesh3dStencil>()` で登録済みである必要があります）。
        let draw_custom = custom_draw_functions.read().id::<DrawMesh3dStencil>();

        // ビューキャッシュからこのビューの MeshPipelineKey を取得。
        // 存在しなければこのビューのパイプライン特殊化は行えずスキップ。
        let Some(&view_key) = view_key_cache.get(&view.retained_view_entity) else {
            continue;
        };

        // デフォルトの mesh3d フィルターを再利用し、このビューで見える Mesh3d エンティティ
        // のセットを取得。存在しなければスキップ。
        let Some(render_visible_mesh_entities) = visible_entities.get::<Mesh3d>() else {
            continue;
        };

        // このビュー用の保留キューを新フレーム用に準備。
        // `PendingCustomMeshQueues::prepare_for_new_frame` は前フレームの保留内容を
        // 今回の処理用にセットアップします。
        let view_pending_custom_mesh_queues = pending_custom_mesh_queues.prepare_for_new_frame(view.retained_view_entity);

        // ------------------------------------------------------------
        // 再特殊化が必要なメッシュと削除されたメッシュをフェーズから除外
        // ------------------------------------------------------------
        // `dirty_specializations.iter_to_dequeue` は、前フレームにフェーズに登録されていたが
        // 今回は削除または再特殊化が必要なメインエンティティを列挙します。
        // これらをフェーズから `remove` して、古い描画命令をクリアします。
        for &main_entity in dirty_specializations.iter_to_dequeue(
            view.retained_view_entity,
            render_visible_mesh_entities,
        ) {
            custom_phase.remove(Entity::PLACEHOLDER, main_entity);
        }

        // ------------------------------------------------------------
        // キューに含めるメッシュの処理
        // ------------------------------------------------------------
        // `dirty_specializations.iter_to_queue` は、今回新たにフェーズに登録すべき
        // （または更新すべき）メイン・レンダーエンティティのペアを列挙します。
        // `mesh_instances_queued_this_iteration_scratch_space` を用いて重複を避けます。
        for (render_entity, visible_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_mesh_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            // マーカーコンポーネント `DrawStencil` が付与されているメッシュのみを
            // キューに追加。`DrawStencil` がなければカスタムパスの対象外なのでスキップ。
            if has_marker.get(*render_entity).is_err() {
                continue;
            }

            // レンダーメッシュインスタンスのキューイングデータを取得。
            // メッシュがまだロードされていない場合（GPUリソース未準備）は保留キューに
            // 登録し、このフレームはスキップして次フレームで再試行します。
            let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(*visible_entity) else {
                // メッシュがロードされていない場合には保留
                view_pending_custom_mesh_queues
                    .current_frame
                    .insert((*render_entity, *visible_entity));
                continue;
            };

            // レンダーメッシュアセットを取得。取得できなければスキップ。
            let Some(mesh) = render_meshes.get(mesh_instance.mesh_asset_id()) else {
                continue;
            };

            // ビューキーをベースに、メッシュのトポロジーとインデックスフォーマットに
            // 対応するフラグをパイプラインキーに追加します。
            let mut mesh_key = view_key;
            mesh_key |= MeshPipelineKey::from_primitive_topology_and_strip_index(
                mesh.primitive_topology(),
                mesh.index_format(),
            );

            // パイプラインキャッシュから特殊化パイプラインIDを取得。
            // `SpecializedMeshPipeline::specialize` を内部で呼び、同じキー・レイアウトなら
            // キャッシュ済みの `CachedRenderPipelineId` を返します。
            let pipeline_id = pipelines.specialize(
                &pipeline_cache,
                &custom_draw_pipeline,
                mesh_key,
                &mesh.layout,
            );

            // 特殊化結果を処理。エラー時はログ出力してスキップ。
            let pipeline_id = match pipeline_id {
                Ok(id) => id,
                Err(err) => {
                    error!("{}", err);
                    continue;
                }
            };

            // ------------------------------------------------------------
            // phase item (Stencil3d) を構築してカスタムレンダーフェーズに追加
            // ------------------------------------------------------------
            // すべての描画データがそろったので、`Stencil3d` フェーズアイテムを構築し、
            // `SortedRenderPhase::add_retained` でフェーズに登録します。
            // `add_retained` で登録されたアイテムは、明示的に削除されるまで
            // フレームをまたいで保持されます。
            custom_phase.add_retained(
                Stencil3d {
                    // ソート情報。`TransparentSortingInfo3d::Sorted` はメッシュの中心点を
                    // ワールド空間で取得し、ビューポート変換を適用した位置を保持します。
                    // `recalculate_sort_keys` でこれを `view.rangefinder3d()` と併用し、
                    // カメラからの距離に変換します。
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
                    // ソート用の距離。ここでは仮の 0.0 とし、
                    // `sort_phase_system` / `recalculate_sort_keys` で毎フレーム更新されます。
                    distance: FloatOrd(0.0),
                    // メインワールドとレンダーワールドのエンティティペア。
                    // ここでは `(Entity::PLACEHOLDER, *visible_entity)` とし、メインエンティティは
                    // プレースホルダー、レンダーエンティティは可視エンティティを使用します。
                    entity: (Entity::PLACEHOLDER, *visible_entity),
                    // キャッシュされたレンダーパイプラインID。
                    pipeline: pipeline_id,
                    // 描画関数ID（`DrawMesh3dStencil`）。
                    draw_function: draw_custom,
                    // バッチ範囲。1インスタンス描画なので `0..1`。
                    batch_range: 0..1,
                    // 追加インデックス。本サンプルでは使用しないため `None`。
                    extra_index: PhaseItemExtraIndex::None,
                    // メッシュがインデックスバッファを使用しているか。
                    indexed: mesh.indexed(),
                }
            );
        }
    }
}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `RenderSystems::QueueMeshes` (bevy_render): メッシュをレンダーフェーズに
//   キューイングするシステムセット。`queue_custom_meshes` はここに登録。
// - `DrawFunctions<P>` (bevy_render::render_phase::draw): 描画関数リソース。
//   `read().id::<T>()` で描画関数IDを取得。
// - `SpecializedMeshPipelines<P>` (bevy_render::render_resource):
//   特殊化パイプラインキャッシュ。`specialize(&cache, pipeline, key, layout)` で
//   `CachedRenderPipelineId` を取得。
// - `PipelineCache` (bevy_render::render_resource): GPUパイプライン作成状態を管理。
// - `RenderAssets<T>` (bevy_render::render_asset): GPUリソース（RenderMesh等）を
//   アセットハンドルキーで保持。
// - `RenderMeshInstances` (bevy_pbr): メッシュインスタンスの変換データを保持。
//   `CpuBuilding` / `GpuBuilding` の2状態を持つ。
// - `BatchedInstanceBuffers<MeshUniform, MeshInputUniform>`:
//   GPUプレプロセッシング時のバッチインスタンスバッファ。
// - `ViewSortedRenderPhases<I>` (bevy_render::render_phase):
//   ビューごとのソート型フェーズ。`get_mut(&retained_view_entity)` で取得。
// - `ViewSortedRenderPhases::get_mut` / `add_retained` / `remove`:
//   フェーズアイテムの取得・登録・削除。
// - `ExtractedView` (bevy_render::view): 抽出済みビュー情報。
//   `retained_view_entity` でビュー固有IDを取得。
// - `RenderVisibleEntities` (bevy_render::view): ビューから見えるエンティティセット。
//   `get::<Mesh3d>()` でメッシュ3Dフィルター付きの可視エンティティを取得。
// - `ViewKeyCache` (bevy_render::camera): ビューから `MeshPipelineKey` をキャッシュ。
// - `DirtySpecializations` (bevy_render::camera): 再特殊化必要エンティティを追跡。
//   `iter_to_dequeue` / `iter_to_queue` で列挙。
// - `PendingQueues` (bevy_render::camera): 未ロードアセットの保留キュー。
//   `PendingCustomMeshQueues` はこれを `Deref`/`DerefMut` でラップ。
// - `prepare_for_new_frame(retained_view_entity)`: 保留キューを新フレーム用に初期化。
// - `With<DrawStencil>` (bevy_ecs::query): マーカーコンポーネントの有無でフィルタ。
// - `Entity::PLACEHOLDER` (bevy_ecs::entity): プレースホルダーエンティティ。
// - `MainEntity` / `MainEntityHashSet` (bevy_render::sync_world):
//   メインワールドエンティティとそのハッシュセット。
// - `FloatOrd` (bevy::math): 全順序比較可能な f32 ラッパー。
// - `TransparentSortingInfo3d` (bevy::core_pipeline::core_3d): 3Dソート用位置情報。
// - `pbr::get_mesh_instance_world_from_local(...)` (bevy::pbr):
//   メッシュインスタンスのローカル→ワールド変換を取得。
// - `MeshPipelineKey::from_primitive_topology_and_strip_index(...)`:
//   トポロジーとストリップフォーマットからパイプラインキーを生成。
// - `PhaseItemExtraIndex::None` (bevy_render::render_phase): 追加インデックスなし。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_render_phase.rs` のモジュール宣言を差し替え:
//
//    mod queue_custom_meshes_annotated;   // 追加
//    // mod queue_custom_meshes;          // 削除またはコメントアウト
//
// 2. 同じく `src/custom_render_phase.rs` の `use` 文を差し替え:
//
//    use queue_custom_meshes_annotated::{PendingCustomMeshQueues, queue_custom_meshes;};
//
// 3. 元の `queue_custom_meshes.rs` はディスク上に残しておき、参照用として比較に使ってください.
//
// ============================================================================
