use bevy_custom_render_phase_practice::*;
// use bevy::prelude;

const SHADER_ASSET_PATH: &str = "shaders/custom_stencil.wesl";


/*
```
/// カスタムレンダーフェーズを登録・構築する自作プラグイン
/// 以下のすべてをまとめてシステムに組み込むプラグイン
impl Plugin for MeshStencilPhasePlugin

/// メッシュの属性やキーに応じてパイプラインディスクリプタ(ラベル付け)を構築 (特殊化) するトレイトの実装
impl SpecializedMeshPipeline for StencilPipeline

/// フェーズアイテム構造体・トレイト
impl PhaseItem for Stencil3d 

// バッチデータの取得用トレイト (GetBatchData) の実装
impl GetBatchData for StencilPipeline

// フルバッチデータ取得トレイト (GetFullBatchData) の実装
impl GetFullBatchData for StencilPipeline 

/// カメラごとのフェーズ抽出システム
fn extract_camera_phases

/// フェーズにどのメッシュを追加するかを決定・キューイングするシステム
fn queue_custom_meshes

/// レンダーパスを構築して実際にステンシルフェーズを描画実行するシステム
fn custom_draw_system
```
*/

mod descriptor_annotated;
mod phase_item_annotated;
mod getbatch_annotated;
mod extract_camera_phases_annotated;
mod queue_custom_meshes_annotated;
mod custom_draw_system_annotated;

use descriptor_annotated::{
    StencilPipeline,
    init_stencil_pipeline,
};
use phase_item_annotated::{
    Stencil3d,
    DrawMesh3dStencil
};

use extract_camera_phases_annotated::extract_camera_phases;

use queue_custom_meshes_annotated::{
    PendingCustomMeshQueues,
    queue_custom_meshes,
};

use custom_draw_system_annotated::custom_draw_system;



#[derive(Component, ExtractComponent, Clone, Copy, Default)]
#[extract_app(RenderApp)]
pub struct DrawStencil;

pub struct MeshStencilPhasePlugin;

impl Plugin for MeshStencilPhasePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(
            (
                ExtractComponentPlugin::<DrawStencil>::default(),
                SortedRenderPhasePlugin::<Stencil3d, MeshPipeline>::new(RenderDebugFlags::default()),
            )
        );

        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
        .init_resource::<SpecializedMeshPipelines<StencilPipeline>>()
        .init_resource::<DrawFunctions<Stencil3d>>()
        .add_render_command::<Stencil3d, DrawMesh3dStencil>()
        .init_resource::<ViewSortedRenderPhases<Stencil3d>>()
        .init_resource::<PendingCustomMeshQueues>()

        // メインワールドのアクティブなCamera3dを抽出して、レンダーワールドのViewSortedRenderPhasesの各ビュー用のフェーズバッファを初期化する
        .add_systems(ExtractSchedule, extract_camera_phases)

        // GPUパイプラインリソース（StencilPipeline）の初期化
        // MeshPipelineとWESL shader assetsをロードしてワールドに差し込む
        .add_systems(
            RenderStartup,
            init_stencil_pipeline.after(MeshPipelineSystems)
        )

        .add_systems(
            Render,
            (
                queue_custom_meshes.in_set(RenderSystems::QueueMeshes),
                sort_phase_system::<Stencil3d>.in_set(RenderSystems::PhaseSort),
                batch_and_prepare_sorted_render_phase::<Stencil3d, StencilPipeline>.in_set(RenderSystems::PrepareResources),
            ),
        )
        .add_systems(
            Core3d,
            custom_draw_system.after(main_opaque_pass_3d).in_set(Core3dSystems::MainPass),
        );

    }
}