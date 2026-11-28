// =============================================================================
// Bevy 0.20 カスタムレンダーフェーズ (Custom Render Phase) 実装サンプル
// 
// 本コードは Bevy 0.20 のカスタムレンダーフェーズの公式サンプルコード `custom_render_phase.rs` に、
// 既存英語コメントの日本語訳と、使用されている各種 API / マクロ / 関数の詳細な日本語インライン解説を追加したものです。
// =============================================================================

use std::ops::Range;

// Bevy のビューポート (Viewport) 定義。カメラの描画領域（スクリーン上の矩形領域）を制御します。
use bevy::camera::Viewport;
// 3D 空間における透明オブジェクトのソート情報 (距離順などの並び替えに必要なデータ)
use bevy::core_pipeline::core_3d::TransparentSortingInfo3d;
// メッシュ属性の圧縮フラグおよび圧縮引数
use bevy::mesh::{MeshAttributeCompressionFlags, MeshCompressionArgs};
// PBR (Physical Based Rendering) 関連のモジュール・システム
use bevy::pbr::{self, MeshPipelineSystems, SetMeshViewEmptyBindGroup, ViewKeyCache};
use bevy::{
    // カメラのメインパス解像度オーバーライド設定
    camera::MainPassResolutionOverride,
    // 3D メイン不透明パス (Main Opaque Pass) およびスケジュール・システムセット
    core_pipeline::{core_3d::main_opaque_pass_3d, schedule::Core3d, Core3dSystems},
    ecs::{
        // Entity のハッシュ化構造体
        entity::EntityHash,
        // ECS システムパラメータのライフタイム非依存参照およびシステムパラメータ項目
        system::{lifetimeless::SRes, SystemParamItem},
    },
    // 浮動小数点数を全順序 (Total Order) で比較・ソートするためのラッパー
    math::FloatOrd,
    // メッシュの頂点バッファレイアウトへの参照型
    mesh::MeshVertexBufferLayoutRef,
    pbr::{
        // メッシュ描画用のレンダリングコマンド、一様バッファ (Uniform)、パイプラインキー
        DrawMesh, MeshInputUniform, MeshPipeline, MeshPipelineKey, MeshPipelineViewLayoutKey,
        MeshUniform, RenderMeshInstances, SetMeshBindGroup, SetMeshViewBindGroup,
    },
    // Bevy のプラットフォーム共通 HashSet
    platform::collections::HashSet,
    // Bevy の主要機能・型を一括インポートするプレリュード
    prelude::*,
    render::{
        // バッチ処理および GPU 前処理関連
        batching::{
            gpu_preprocessing::{
                batch_and_prepare_sorted_render_phase, BatchedInstanceBuffers,
                IndirectParametersMetadata, UntypedPhaseIndirectParametersBuffers,
            },
            GetBatchData, GetFullBatchData,
        },
        // カメラおよび特殊化 (Specialization) の状態管理
        camera::{DirtySpecializations, ExtractedCamera, PendingQueues},
        // メインワールドからレンダーワールドへコンポーネントを抽出 (Extract) するプラグイン
        extract_component::{ExtractComponent, ExtractComponentPlugin},
        // メッシュアロケータおよびレンダーメッシュ
        mesh::{allocator::MeshAllocator, RenderMesh},
        // レンダリング用アセットの保持リソース
        render_asset::RenderAssets,
        // レンダーフェーズ (Render Phase) 構築用の各種トレイトおよび構造体
        render_phase::{
            sort_phase_system, AddRenderCommand, CachedRenderPipelinePhaseItem, DrawFunctionId,
            DrawFunctions, PhaseItem, PhaseItemExtraIndex, SetItemPipeline, SortedPhaseItem,
            SortedRenderPhasePlugin, ViewSortedRenderPhases,
        },
        // WGPU/WebGPU レンダリングリソース (パイプライン、シェーダー、パス設定など)
        render_resource::{
            CachedRenderPipelineId, ColorTargetState, ColorWrites, Face, FragmentState,
            PipelineCache, PrimitiveState, RenderPassDescriptor, RenderPipelineDescriptor,
            SpecializedMeshPipeline, SpecializedMeshPipelineError, SpecializedMeshPipelines,
            VertexState,
        },
        // レンダリングコンテキストおよびビュークエリ
        renderer::{RenderContext, ViewQuery},
        // メインエンティティとレンダーワールド間でのエンティティ同期
        sync_world::{MainEntity, MainEntityHashSet},
        // 抽出されたビュー情報およびレンダリング対象の可視エンティティ
        view::{ExtractedView, RenderVisibleEntities, RetainedViewEntity, ViewTarget},
        // レンダリングサブアプリ (RenderApp) およびスケジュール
        Extract, Render, RenderApp, RenderDebugFlags, RenderStartup, RenderSystems,
    },
};
use indexmap::IndexMap;
use nonmax::NonMaxU32;

// カスタムステンシルシェーダーのパス定義 (Bevy 0.20 では WESL 規格の .wesl ファイルを使用)
const SHADER_ASSET_PATH: &str = "shaders/custom_stencil.wesl";

fn main() {
    // App::new(): Bevy アプリケーションのエントリーポイントを生成
    App::new()
        // DefaultPlugins: ウィンドウ、入力、描画等の標準プラグイン群を追加
        // MeshStencilPhasePlugin: 本サンプルで定義するカスタムレンダーフェーズのプラグインを追加
        .add_plugins((DefaultPlugins, MeshStencilPhasePlugin))
        // Startup スケジュールで初期セットアップシステムを実行
        .add_systems(Startup, setup)
        .run();
}

/// シーンの初期セットアップ (メッシュ、マテリアル、カメラ、ライトの生成)
fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    // 円形の床メッシュの生成 (カスタムパスの対象外)
    // [翻訳/解説]: 円形のベース床
    commands.spawn((
        // Mesh3d: Bevy 0.20 で導入された 3D メッシュコンポーネント
        Mesh3d(meshes.add(Circle::new(4.0))),
        // MeshMaterial3d: Bevy 0.20 の 3D マテリアルコンポーネント (白色の標準マテリアル)
        MeshMaterial3d(materials.add(Color::WHITE)),
        // Transform: 90度回転させて水平面に配置
        Transform::from_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    ));

    // 立方体メッシュの生成 (カスタムパスの対象)
    // [翻訳/解説]: 立方体。この立方体はメインパスでレンダリングされますが、カスタムパスでも描画されます。
    //               結果としてライティングなしの赤い立方体として描画されます。
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 144, 255))),
        Transform::from_xyz(0.0, 0.5, 0.0),
        // DrawStencil: カスタムパスで描画対象とするメッシュを識別するためのマーカーコンポーネント。
        // 円(Circle)にはこのコンポーネントが付与されていないため、カスタムパスでは描画されません。
        DrawStencil,
    ));

    // 球体メッシュの生成 (カスタムパスの対象、圧縮頂点属性のデモ)
    commands.spawn((
        Mesh3d(
            meshes.add(
                Sphere::new(0.5)
                    .mesh()
                    .build()
                    .compressed_mesh(&MeshCompressionArgs::regular())
                    .unwrap(),
            ),
        ),
        MeshMaterial3d(materials.add(Color::srgb_u8(124, 255, 144))),
        Transform::from_xyz(2.0, 0.5, 0.0),
        // カスタムパスでの描画対象マーカー
        DrawStencil,
    ));

    // ポイントライト (点光源) の配置
    commands.spawn((
        PointLight {
            shadow_maps_enabled: true,
            ..default()
        },
        Transform::from_xyz(4.0, 8.0, 4.0),
    ));

    // 3D カメラの配置
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-2.0, 4.5, 9.0).looking_at(Vec3::ZERO, Vec3::Y),
        // サンプルをシンプルにするため MSAA (マルチサンプル抗アリニアシング) を無効化
        Msaa::Off,
    ));
}

/// メインワールドから RenderApp へ自動抽出されるマーカーコンポーネント
/// `ExtractComponent`: メインワールドからレンダーワールドへ自動転送されるコンポーネント型に導出
/// `#[extract_app(RenderApp)]`: Bevy 0.20 で導入された bevy_extract 属性。転送先のサブアプリを指定
#[derive(Component, ExtractComponent, Clone, Copy, Default)]
#[extract_app(RenderApp)]
struct DrawStencil;

/// カスタムレンダーフェーズを登録・構築する Bevy プラグイン
struct MeshStencilPhasePlugin;
impl Plugin for MeshStencilPhasePlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            // DrawStencil コンポーネントをメインワールドからレンダーワールドへ抽出するプラグイン
            ExtractComponentPlugin::<DrawStencil>::default(),
            // Stencil3d フェーズのソート済みレンダーフェーズプラグインを登録
            SortedRenderPhasePlugin::<Stencil3d, MeshPipeline>::new(RenderDebugFlags::default()),
        ));

        // メインアプリから RenderApp サブアプリを取得
        let Some(render_app) = app.get_sub_app_mut(RenderApp) else {
            return;
        };

        render_app
            // 特殊化パイプラインのリソースを初期化
            .init_resource::<SpecializedMeshPipelines<StencilPipeline>>()
            // 描画関数テーブルを初期化
            .init_resource::<DrawFunctions<Stencil3d>>()
            // Stencil3d フェーズに対する描画コマンド (DrawMesh3dStencil) を追加
            .add_render_command::<Stencil3d, DrawMesh3dStencil>()
            // ビューごとのソート済みフェーズリソースを初期化
            .init_resource::<ViewSortedRenderPhases<Stencil3d>>()
            // 保留中のメッシュキューリソースを初期化
            .init_resource::<PendingCustomMeshQueues>()
            // RenderStartup スケジュールで StencilPipeline を初期化 (MeshPipelineSystems の後に実行)
            .add_systems(
                RenderStartup,
                init_stencil_pipeline.after(MeshPipelineSystems),
            )
            // ExtractSchedule スケジュールでカメラのフェーズ情報を抽出
            .add_systems(ExtractSchedule, extract_camera_phases)
            // Render スケジュール内で各種レンダーシステムを適切なシステムセットに登録
            .add_systems(
                Render,
                (
                    queue_custom_meshes.in_set(RenderSystems::QueueMeshes),
                    sort_phase_system::<Stencil3d>.in_set(RenderSystems::PhaseSort),
                    batch_and_prepare_sorted_render_phase::<Stencil3d, StencilPipeline>
                        .in_set(RenderSystems::PrepareResources),
                ),
            )
            // Core3d スケジュール内で、メイン不透明パス (main_opaque_pass_3d) の後にカスタム描画システムを実行
            .add_systems(
                Core3d,
                custom_draw_system
                    .after(main_opaque_pass_3d)
                    .in_set(Core3dSystems::MainPass),
            );
    }
}

/// ステンシル描画専用のグラフィックスパイプラインを保持するリソース
#[derive(Resource)]
struct StencilPipeline {
    /// Bevy が定義する基本メッシュパイプライン
    /// [翻訳/解説]: 既存の Bevy メッシュのステンシルを描画するため、デフォルトのパイプラインを可能な限り再利用します。
    mesh_pipeline: MeshPipeline,
    /// このパイプラインで使用するシェーダーのアセットハンドル
    /// [翻訳/解説]: 簡略化のため、パイプライン構造体にシェーダーハンドルを直接保持しています。
    shader_handle: Handle<Shader>,
}

/// ステンシルパイプラインの初期化システム
fn init_stencil_pipeline(
    mut commands: Commands,
    mesh_pipeline: Res<MeshPipeline>,
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(StencilPipeline {
        mesh_pipeline: mesh_pipeline.clone(),
        shader_handle: asset_server.load(SHADER_ASSET_PATH),
    });
}

/// メッシュの属性やキーに応じてパイプラインディスクリプタを構築 (特殊化) するトレイトの実装
/// [翻訳/解説]: SpecializedMeshPipeline の詳細な動作については specialized_mesh_pipeline のサンプルを参照してください。
impl SpecializedMeshPipeline for StencilPipeline {
    type Key = MeshPipelineKey;

    fn specialize(
        &self,
        key: Self::Key,
        layout: &MeshVertexBufferLayoutRef,
    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {
        let mut shader_defs = Vec::new();
        let mut vertex_attributes = Vec::new();

        // 頂点位置属性 (POSITION) が含まれている場合の処理
        // [翻訳/解説]: このシェーダーではメッシュの位置データのみを使用するため、それのみを指定します。
        if layout.0.contains(Mesh::ATTRIBUTE_POSITION) {
            // 頂点位置が圧縮されている場合、対応するシェーダー定義フラグをセット
            if layout
                .0
                .get_attribute_compression()
                .contains(MeshAttributeCompressionFlags::COMPRESS_POSITION)
            {
                shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into());
            }
            // シェーダーの location(0) に POSITION 属性を配置
            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));
        }

        // 頂点属性リストから適切な VertexBufferLayout を自動生成
        // [翻訳/解説]: 頂点属性に基づいて適切な VertexBufferLayout を自動生成します。
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;
        let view_layout = self
            .mesh_pipeline
            .get_view_layout(MeshPipelineViewLayoutKey::from(key));

        Ok(RenderPipelineDescriptor {
            label: Some("Specialized Mesh Pipeline".into()),
            // デフォルトのメッシュパイプラインと同じバインドグループ構造を再利用
            // [翻訳/解説]: Bevy のデータを再利用するため、デフォルトのメッシュパイプラインと同じバインドグループを使用します。
            layout: vec![
                // バインドグループ 0: View ユニフォーム
                view_layout.main_layout,
                // バインドグループ 1: 空のバインドグループ
                view_layout.empty_layout,
                // バインドグループ 2: Mesh ユニフォーム (モデル変換行列など)
                self.mesh_pipeline.mesh_layouts.model_only.clone(),
            ],
            // 頂点シェーダー設定
            vertex: VertexState {
                shader: self.shader_handle.clone(),
                shader_defs: shader_defs.clone(),
                buffers: vec![vertex_buffer_layout],
                ..default()
            },
            // フラグメントシェーダー設定
            fragment: Some(FragmentState {
                shader: self.shader_handle.clone(),
                shader_defs,
                targets: vec![Some(ColorTargetState {
                    format: key.target_format(),
                    blend: None,
                    write_mask: ColorWrites::ALL,
                })],
                ..default()
            }),
            // プリミティブ設定 (カリングモードを裏面カリング Back に設定)
            primitive: PrimitiveState {
                topology: key.primitive_topology(),
                strip_index_format: key.strip_index_format(),
                cull_mode: Some(Face::Back),
                ..default()
            },
            // [翻訳/解説]: 一般的には MSAA 用にパイプラインを特殊化することが推奨されますが、常に対応可能とは限りません。
            ..default()
        })
    }
}

/// 3D メッシュを描画するために Bevy が提供するレンダリングコマンドのタプル型エイリアス
/// [翻訳/解説]: Bevy で定義済みのレンダーコマンドを再利用して 3D メッシュを描画します
type DrawMesh3dStencil = (
    // パイプラインをレンダーパスにセット
    SetItemPipeline,
    // グループ 0 に View バインディングをセット
    SetMeshViewBindGroup<0>,
    // グループ 1 に空のバインディングをセット
    SetMeshViewEmptyBindGroup<1>,
    // グループ 2 に Mesh バインディングをセット
    SetMeshBindGroup<2>,
    // メッシュのドローコールを実行
    DrawMesh,
);

/// カスタムレンダーフェーズで描画されるエンティティごとに必要なデータ構造体
/// [翻訳/解説]: Bevy の ViewSortedRenderPhase を使用する際にエンティティごとに必要となるデータです。
///               バッチ処理フェーズ (Batched Phase) の場合は構造が異なります。
///               ソート済みフェーズは実装が容易ですが、バッチ処理フェーズの例については Opaque2d を参照してください。
struct Stencil3d {
    /// 視点 (View) からの距離に基づいてオブジェクトをソートするための情報
    pub sorting_info: TransparentSortingInfo3d,
    /// ソート用の浮動小数点距離値
    pub distance: FloatOrd,
    /// メインワールドとレンダーワールドのエンティティペア
    pub entity: (Entity, MainEntity),
    /// キャッシュされたレンダーパイプライン ID
    pub pipeline: CachedRenderPipelineId,
    /// 描画関数の ID
    pub draw_function: DrawFunctionId,
    /// バッチ範囲 (非バッチフェーズでは 0..1)
    pub batch_range: Range<u32>,
    /// フェーズ項目の追加インデックス
    pub extra_index: PhaseItemExtraIndex,
    /// メッシュがインデックスバッファを使用しているかどうかのフラグ
    pub indexed: bool,
}

// フェーズ項目 (PhaseItem) トレイトの実装
// [翻訳/解説]: フェーズ項目の記述詳細については custom_phase_item サンプルを参照してください。
impl PhaseItem for Stencil3d {
    #[inline]
    fn entity(&self) -> Entity {
        self.entity.0
    }

    #[inline]
    fn main_entity(&self) -> MainEntity {
        self.entity.1
    }

    #[inline]
    fn draw_function(&self) -> DrawFunctionId {
        self.draw_function
    }

    #[inline]
    fn batch_range(&self) -> &Range<u32> {
        &self.batch_range
    }

    #[inline]
    fn batch_range_mut(&mut self) -> &mut Range<u32> {
        &mut self.batch_range
    }

    #[inline]
    fn extra_index(&self) -> PhaseItemExtraIndex {
        self.extra_index.clone()
    }

    #[inline]
    fn batch_range_and_extra_index_mut(&mut self) -> (&mut Range<u32>, &mut PhaseItemExtraIndex) {
        (&mut self.batch_range, &mut self.extra_index)
    }
}

// ソート可能なフェーズ項目 (SortedPhaseItem) トレイトの実装
impl SortedPhaseItem for Stencil3d {
    type SortKey = FloatOrd;

    #[inline]
    fn sort_key(&self) -> Self::SortKey {
        self.distance
    }

    #[inline]
    fn sort(items: &mut IndexMap<(Entity, MainEntity), Stencil3d, EntityHash>) {
        items.sort_by_key(|_, phase_item: &Stencil3d| phase_item.distance);
    }

    fn recalculate_sort_keys(
        items: &mut IndexMap<(Entity, MainEntity), Self, EntityHash>,
        view: &ExtractedView,
    ) {
        // 各フェーズ項目の視点からの距離を再計算
        let rangefinder = view.rangefinder3d();
        for item in items.values_mut() {
            item.distance = FloatOrd(item.sorting_info.sort_distance(&rangefinder));
        }
    }

    #[inline]
    fn indexed(&self) -> bool {
        self.indexed
    }
}

// キャッシュされたパイプラインフェーズ項目 (CachedRenderPipelinePhaseItem) トレイトの実装
impl CachedRenderPipelinePhaseItem for Stencil3d {
    #[inline]
    fn cached_pipeline(&self) -> CachedRenderPipelineId {
        self.pipeline
    }
}

// バッチデータの取得用トレイト (GetBatchData) の実装
impl GetBatchData for StencilPipeline {
    type Param = (SRes<RenderMeshInstances>, SRes<MeshAllocator>);
    // アセット ID を比較データとして保持し、異なるメッシュが誤ってマルチドローされないように制御
    // [翻訳/解説]: バッチセット比較データに AssetId<Mesh> を配置することで、Bevy が異なるメッシュを持つ項目を
    //               誤って一括描画することを防ぎます。このシンプルな例ではこれで十分です。
    type BatchSetCompareData = AssetId<Mesh>;
    type BatchCompareData = ();
    type BufferData = MeshUniform;

    fn get_batch_data(
        (mesh_instances, mesh_allocator): &SystemParamItem<Self::Param>,
        (_entity, main_entity): (Entity, MainEntity),
    ) -> Option<(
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

// フルバッチデータ取得トレイト (GetFullBatchData) の実装
impl GetFullBatchData for StencilPipeline {
    type BufferInputData = MeshInputUniform;

    fn get_index_and_compare_data(
        (mesh_instances, _): &SystemParamItem<Self::Param>,
        main_entity: MainEntity,
    ) -> Option<(
        NonMaxU32,
        Option<(Self::BatchSetCompareData, Self::BatchCompareData)>,
    )> {
        // [翻訳/解説]: このメソッドは GPU ビルドモード中にのみ呼び出される必要があります。
        let RenderMeshInstances::GpuBuilding(ref mesh_instances) = **mesh_instances else {
            error!(
                "`get_index_and_compare_data` should never be called in CPU mesh uniform building mode"
            );
            return None;
        };
        let mesh_instance = mesh_instances.get(&main_entity)?;
        Some((
            NonMaxU32::new(mesh_instance.gpu_specific.current_uniform_index())?,
            mesh_instance
                .should_batch()
                .then_some((mesh_instance.mesh_asset_id(), ())),
        ))
    }

    fn get_binned_batch_data(
        (mesh_instances, mesh_allocator): &SystemParamItem<Self::Param>,
        main_entity: MainEntity,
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
        ))
    }

    fn write_batch_indirect_parameters_metadata(
        indexed: bool,
        base_output_index: u32,
        batch_set_index: Option<NonMaxU32>,
        indirect_parameters_buffers: &mut UntypedPhaseIndirectParametersBuffers,
        indirect_parameters_offset: u32,
    ) {
        // [翻訳/解説]: IndirectParameters は異なるレイアウトを持つ場合でも両方の構造体をカバーすることに注意してください。
        let indirect_parameters = IndirectParametersMetadata {
            base_output_index,
            batch_set_index: match batch_set_index {
                None => !0,
                Some(batch_set_index) => u32::from(batch_set_index),
            },
            // GPU によって書き込まれるフィールド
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

/// カメラごとのフェーズ抽出システム
/// [翻訳/解説]: フェーズを定義する際、メインワールドから抽出してレンダーワールドのリソースへ追加します。
///               そのフェーズを使用するすべてのビューをリソースに提供する必要があります。
fn extract_camera_phases(
    mut stencil_phases: ResMut<ViewSortedRenderPhases<Stencil3d>>,
    cameras: Extract<Query<(Entity, &Camera), With<Camera3d>>>,
    mut live_entities: Local<HashSet<RetainedViewEntity>>,
) {
    live_entities.clear();
    for (main_entity, camera) in &cameras {
        if !camera.is_active {
            continue;
        }
        // メインカメラ用の RetainedViewEntity を生成 (サブビューインデックス 0)
        // [翻訳/解説]: これはメインカメラであるため、最初のサブビューインデックス (0) を使用します
        let retained_view_entity = RetainedViewEntity::new(main_entity.into(), None, 0);

        stencil_phases.prepare_for_new_frame(retained_view_entity);
        live_entities.insert(retained_view_entity);
    }

    // 非アクティブとなったビューのクリーンアップ
    // [翻訳/解説]: 削除されたすべてのビューをクリアします
    stencil_phases.retain(|camera_entity, _| live_entities.contains(camera_entity));
}

/// マテリアルのロード完了待ちなどで特異化を保留しているメッシュキューを保持する構造体
/// [翻訳/解説]: マテリアルがまだロードされていない等の理由で特異化できないメッシュを保存するリソース。
///               詳細については PendingQueues のドキュメントを参照してください。
#[derive(Default, Deref, DerefMut, Resource)]
struct PendingCustomMeshQueues(pub PendingQueues);

/// フェーズにどのメッシュを追加するかを決定・キューイングするシステム
/// [翻訳/解説]: カスタムフェーズを作成する上で非常に重要なステップです。どのメッシュをフェーズに追加するかを決定します。
fn queue_custom_meshes(
    custom_draw_functions: Res<DrawFunctions<Stencil3d>>,
    mut pipelines: ResMut<SpecializedMeshPipelines<StencilPipeline>>,
    pipeline_cache: Res<PipelineCache>,
    custom_draw_pipeline: Res<StencilPipeline>,
    render_meshes: Res<RenderAssets<RenderMesh>>,
    render_mesh_instances: Res<RenderMeshInstances>,
    maybe_batched_instance_buffers: Option<
        Res<BatchedInstanceBuffers<MeshUniform, MeshInputUniform>>,
    >,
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

        // 3D メッシュフィルターの可視エンティティを取得
        // [翻訳/解説]: このフェーズは任意の 3D メッシュで動作するため、デフォルトの Mesh3d フィルターを再利用できます
        let Some(render_visible_mesh_entities) = visible_entities.get::<Mesh3d>() else {
            continue;
        };

        let view_pending_custom_mesh_queues =
            pending_custom_mesh_queues.prepare_for_new_frame(view.retained_view_entity);

        // 再特殊化が必要なメッシュおよび削除されたメッシュをフェーズから解除
        // [翻訳/解説]: まず、再特殊化が必要なメッシュおよび削除されたメッシュをビンから削除します
        for &main_entity in dirty_specializations
            .iter_to_dequeue(view.retained_view_entity, render_visible_mesh_entities)
        {
            custom_phase.remove(Entity::PLACEHOLDER, main_entity);
        }

        // キューイング対象のメッシュを順次処理
        for (render_entity, visible_entity) in dirty_specializations.iter_to_queue(
            view.retained_view_entity,
            render_visible_mesh_entities,
            &view_pending_custom_mesh_queues.prev_frame,
            &mut mesh_instances_queued_this_iteration_scratch_space,
        ) {
            // マーカーコンポーネント (DrawStencil) が付与されているエンティティのみをキューに追加
            // [翻訳/解説]: マーカーコンポーネントを持つメッシュのみをこのフェーズのキューに追加します
            if has_marker.get(*render_entity).is_err() {
                continue;
            }
            let Some(mesh_instance) = render_mesh_instances.render_mesh_queue_data(*visible_entity)
            else {
                // メッシュがまだロードされていない場合は保留キューに追加
                // [翻訳/解説]: メッシュを取得できなかったため (未ロードの可能性)、保留中のキューリストに追加してスキップします
                view_pending_custom_mesh_queues
                    .current_frame
                    .insert((*render_entity, *visible_entity));
                continue;
            };
            let Some(mesh) = render_meshes.get(mesh_instance.mesh_asset_id()) else {
                continue;
            };

            // メッシュのトポロジーおよびインデックス形式に基づいてパイプラインキーを特異化
            // [翻訳/解説]: 現在のメッシュエンティティに合わせてキーを特殊化します。
            //               この例ではメッシュのプリミティブトポロジーのみに基づいて特殊化しています。
            let mut mesh_key = view_key;
            mesh_key |= MeshPipelineKey::from_primitive_topology_and_strip_index(
                mesh.primitive_topology(),
                mesh.index_format(),
            );

            // パイプラインキャッシュから特異化パイプライン ID を取得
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

            // フェーズ項目 (Stencil3d) を構築してカスタムレンダーフェーズに追加
            // [翻訳/解説]: この時点でフェーズ項目を作成してフェーズに追加するために必要なすべてのデータが揃いました
            custom_phase.add_retained(Stencil3d {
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
                // ソート済みフェーズ項目はバッチ処理されません
                batch_range: 0..1,
                extra_index: PhaseItemExtraIndex::None,
                indexed: mesh.indexed(),
            });
        }
    }
}

/// レンダーパスを構築して実際にステンシルフェーズを描画実行するシステム
fn custom_draw_system(
    world: &World,
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        Option<&MainPassResolutionOverride>,
    )>,
    stencil_phases: Res<ViewSortedRenderPhases<Stencil3d>>,
    mut ctx: RenderContext,
) {
    let view_entity = view.entity();
    let (camera, extracted_view, target, resolution_override) = view.into_inner();

    let Some(stencil_phase) = stencil_phases.get(&extracted_view.retained_view_entity) else {
        return;
    };

    // レンダーパスディスクリプタの構築
    let mut render_pass = ctx.begin_tracked_render_pass(RenderPassDescriptor {
        label: Some("stencil pass"),
        // ViewTarget のカラーアタッチメントに直接書き込み
        // [翻訳/解説]: サンプルの目的上、ViewTarget に直接書き込みます。
        //               実際のステンシルパスではカスタムテクスチャに書き込み、後続パスでカスタムエフェクトに使用します。
        color_attachments: &[Some(target.get_color_attachment())],
        // デプスバッファはバインドしない設定
        // [翻訳/解説]: このパスにはデプスバッファをバインドしません
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });

    // カメラビューポートの設定
    if let Some(viewport) =
        Viewport::from_viewport_and_override(camera.viewport.as_ref(), resolution_override)
    {
        render_pass.set_camera_viewport(&viewport);
    }

    // レンダーフェーズの描画コマンド一括実行
    if let Err(err) = stencil_phase.render(&mut render_pass, world, view_entity) {
        error!("Error encountered while rendering the stencil phase {err:?}");
    }
}
