use bevy_custom_render_phase_practice::*;

use crate::custom_render_phase::SHADER_ASSET_PATH;

// ============================================================================
// descriptor_annotated.rs
// made by neotron 3.5 super VL
//
// Bevy 0.20 対応。カスタムレンダーパイプラインリソース `StencilPipeline` と
// その初期化システム `init_stencil_pipeline`、および `SpecializedMeshPipeline`
// トレイトの実装を注釈付きで解説したファイルです。
//
// このファイルは `src/custom_render_phase/descriptor.rs` と同じ階層に
// 配置します。元のファイルを直接編集せず、学習・比較用の参考実装
// として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール
// (`src/custom_render_phase.rs`) に `mod descriptor_annotated;` を追加し、
// `mod descriptor;` を削除（またはコメントアウト）して重複定義を避け、
// `use` 文も `descriptor_annotated` 経由に差し替えてください。
//
// ============================================================================

// ----------------------------------------------------------------------------
// 概要
//
// `StencilPipeline` は、Bevy標準の `MeshPipeline` を再利用しつつ、カスタム
// WESL シェーダー（`custom_stencil.wesl`）を組み合わせたレンダーパイプライン
// リソースです。`SpecializedMeshPipeline` トレイトを実装することで、
// メッシュの頂点レイアウトやトポロジーに応じて `RenderPipelineDescriptor`
// を動的に構築（特殊化）できます。

// ============================================================================
// StencilPipeline リソース
// ============================================================================

/// カスタムレンダーパイプラインリソース。
///
/// Bevy標準の `MeshPipeline`（ビュー・メッシュバインドグループレイアウトを
//  保持）と、カスタムシェーダーアセットへのハンドルを保持します。
/// `#[derive(Resource)]` によりレンダーアプリのリソースとして登録され、
/// `queue_custom_meshes` や `SpecializedMeshPipeline::specialize` から参照されます。
#[derive(Resource)]
pub struct StencilPipeline {
    /// Bevy標準のメッシュパイプライン。ビュー行列・射影行列等を含む
    /// バインドグループ0のレイアウト（`view_layout.main_layout`）や、
    /// 空レイアウト（`view_layout.empty_layout`）、モデル行列専用の
    /// メッシュレイアウト（`mesh_layouts.model_only`）を再利用します。
    /// これにより、独自パイプラインでありながらBevyの標準ビューユニフォーム
    /// およびメッシュユニフォームとの互換性を維持できます。
    pub mesh_pipeline: MeshPipeline,

    /// カスタムシェーダーアセット（`custom_stencil.wesl`）へのハンドル。
    /// `asset_server.load(SHADER_ASSET_PATH)` で非同期にロードされ、
    /// パイプラインの頂点シェーダ・フラグメントシェーダとして使用されます。
    pub shader_handle: Handle<Shader>,
}

/// `StencilPipeline` リソースを初期化するシステム。
///
/// `RenderStartup` スケジュールで実行され、`MeshPipelineSystems` の完了後に
/// 実行されるよう順序制約（`.after(MeshPipelineSystems)`）がつけられます。
/// これは `MeshPipeline` リソースが先に初期化されている必要があるためです。
///
/// コマンドバッファ。リソースの挿入やエンティティのスポーンなどを記録します。
pub fn init_stencil_pipeline(
    // コマンドバッファ。リソースの挿入やエンティティのスポーンなどを記録します。
    mut commands: Commands,
    // レンダーアプリの `MeshPipeline` リソースへの参照。
    mesh_pipeline: Res<MeshPipeline>,
    // アセットサーバー。シェーダーなどのアセットを非同期ロードします。
    asset_server: Res<AssetServer>,
) {
    commands.insert_resource(
        StencilPipeline {
            // `MeshPipeline` は `Clone` 可能で、ビュー・メッシュレイアウトを
            // コピーして保持します。
            mesh_pipeline: mesh_pipeline.clone(),
            // カスタムシェーダーをロード。ロード完了までハンドルは
            // 未ロード状態ですが、パイプライン記述子構築時にハンドル自体を
            // 参照するだけなので問題ありません（実際のシェーダ処理は
            // ロード完了後にGPUへ渡されます）。
            shader_handle: asset_server.load(SHADER_ASSET_PATH),
        }
    );
}

// ============================================================================
// SpecializedMeshPipeline トレイトの実装
// ============================================================================

/// `SpecializedMeshPipeline` は、パイプラインキャッシュ (`PipelineCache`) と
/// 連携し、メッシュのキー（`MeshPipelineKey`）や頂点レイアウトに応じて
/// `RenderPipelineDescriptor` を動的に構築するトレイトです。
///
/// `SpecializedMeshPipelines<StencilPipeline>` リソースがキャッシュを管理し、
/// 同一キー・レイアウトに対しては重複してパイプラインを作成しません。
impl SpecializedMeshPipeline for StencilPipeline {
    /// 特殊化キーの型。`MeshPipelineKey` は MSAAサンプル数、ターゲットカラー
    /// フォーマット、プリミティブトポロジーなどのビットフラグを持ち、
    /// パイプラインの一意性を決定します。
    type Key = MeshPipelineKey;

    /// レンダーパイプライン記述子を特殊化して生成します。
    ///
    /// 引数:
    ///   `key`     - `MeshPipelineKey`。MSAA設定、カラーフォーマット、トポロジー等。
    ///   `layout`  - `MeshVertexBufferLayoutRef`。メッシュの頂点バッファレイアウトへの参照。
    ///
    /// 戻り値: `Result<RenderPipelineDescriptor, SpecializedMeshPipelineError>`。
    /// 特殊化に成功すればパイプライン記述子、失敗すればエラーを返します。
    fn specialize(
        &self,
        key: Self::Key,
        layout: &MeshVertexBufferLayoutRef,
    ) -> Result<RenderPipelineDescriptor, SpecializedMeshPipelineError> {
        let mut shader_defs = Vec::new();
        let mut vertex_attributes = Vec::new();

        // ----------------------------------------------------------------
        // メッシュの位置データのみを取得する
        // 本サンプルではメッシュの位置情報のみを使用し、法線・UV等は使用しない。
        // ----------------------------------------------------------------
        if layout.0.contains(Mesh::ATTRIBUTE_POSITION) {
            // 圧縮頂点（`MeshCompressionArgs`）が有効であれば、シェーダー定義を追加し
            // シェーダー側で圧縮位置を展開（`decompress_vertex_position`）する。
            if layout
                .0
                .get_attribute_compression()
                .contains(MeshAttributeCompressionFlags::COMPRESS_POSITION)
            {
                shader_defs.push("VERTEX_POSITIONS_COMPRESSED".into());
            }

            // シェーダーの location(0) に POSITION 属性を配置する。
            vertex_attributes.push(Mesh::ATTRIBUTE_POSITION.at_shader_location(0));
        }

        // 頂点属性リストから `VertexBufferLayout` を生成する。
        // 属性が見つからない場合（`None`）は特殊化失敗として `?` でエラーを返す。
        let vertex_buffer_layout = layout.0.get_layout(&vertex_attributes)?;

        // ビュー uniform 用のバインドグループレイアウトを取得。
        // `MeshPipelineViewLayoutKey::from(key)` から、MSAAやフォーマットに応じた
        // ビューレイアウトキーを生成し、`MeshPipeline::get_view_layout` で取得。
        let view_layout = self.mesh_pipeline.get_view_layout(MeshPipelineViewLayoutKey::from(key));

        // ----------------------------------------------------------------
        // RenderPipelineDescriptor を構築
        // ----------------------------------------------------------------
        Ok(RenderPipelineDescriptor {
            label: Some("Specialized Mesh Pipeline".into()),

            // デフォルトのメッシュパイプラインを再利用し、同じバインドグループを
            // 使用する。これによりビュー・メッシュユニフォームとの整合性が取れる。
            layout: vec![
                view_layout.main_layout,   // binding group 0: view uniform (ビュー行列等)
                view_layout.empty_layout,  // binding group 1: empty (マテリアル未使用パス)
                self.mesh_pipeline.mesh_layouts.model_only.clone(), // binding group 2: mesh uniform (モデル行列)
            ],

            // 頂点シェーダーの設定。
            vertex: VertexState {
                shader: self.shader_handle.clone(),
                shader_defs: shader_defs.clone(),
                buffers: vec![vertex_buffer_layout],
                ..default()
            },

            // フラグメントシェーダーの設定。
            fragment: Some(FragmentState {
                shader: self.shader_handle.clone(),
                shader_defs,
                // カラーターゲットは1つ。フォーマットは `key.target_format()`
                // （スワップチェーンやビューテクスチャのフォーマット）に合わせる。
                targets: vec![Some(ColorTargetState {
                    format: key.target_format(),
                    blend: None,          // ブレンドなし（ステンシルパスでは不要）
                    write_mask: ColorWrites::ALL, // すべての色チャンネルに書き込み
                })],
                ..default()
            }),

            // プリミティブ設定。
            // カリングモードを裏面カリング（Back）に設定し、表面だけを描画。
            primitive: PrimitiveState {
                topology: key.primitive_topology(),       // キーからトポロジーを取得
                strip_index_format: key.strip_index_format(), // ストリップ形式のインデックスフォーマット
                cull_mode: Some(Face::Back),              // 裏面をカリング
                ..default()
            },

            // MSAA、深度ステンシルなどはデフォルト（..default()）。
            // 本サンプルでは `custom_draw_system` 側で深度ステンシルアタッチメントを
            // `None` にしているため、ここではパイプラインの深度ステンシル状態もデフォルト。
            ..default()
        })
    }
}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `Resource` (bevy_ecs): リソースとして登録するためのderiveマクロ。
// - `MeshPipeline` (bevy_pbr): ビュー・メッシュバインドグループレイアウトを
//   保持するBevy標準パイプラインリソース。
// - `Handle<Shader>` (bevy_asset): シェーダーアセットへの非同期ロードハンドル。
// - `SpecializedMeshPipeline` (bevy_render::render_resource):
//   パイプラインをキー・レイアウトごとに動的特殊化するトレイト。
// - `type Key = MeshPipelineKey` (bevy_pbr): MSAA/フォーマット/トポロジー等の
//   パイプライン一意性キー。
// - `MeshPipelineKey::target_format()` / `primitive_topology()` / `strip_index_format()`:
//   キーから各種パイプライン設定を取り出すメソッド。
// - `MeshVertexBufferLayoutRef` (bevy::mesh): 頂点バッファレイアウトへの参照。
// - `Mesh::ATTRIBUTE_POSITION` / `at_shader_location(0)`:
//   頂点属性とシェーダーのlocationの紐付け。
// - `MeshAttributeCompressionFlags::COMPRESS_POSITION` (bevy::mesh):
//   圧縮頂点位置フラグ。
// - `MeshPipelineViewLayoutKey::from(key)`: ビューレイアウトキー生成。
// - `MeshPipeline::get_view_layout(...)`: ビュー uniform バインドグループレイアウト取得。
// - `RenderPipelineDescriptor` (bevy_render::render_resource): GPUパイプライン記述子。
// - `VertexState` / `FragmentState` / `ColorTargetState`:
//   シェーダーステージおよびカラーターゲットの設定。
// - `PrimitiveState` (bevy_render::render_resource): トポロジー・カリング等の原始形状設定。
// - `Face::Back` (bevy_render::render_resource): 裏面カリング。
// - `ColorWrites::ALL` (bevy_render::render_resource): 全色チャンネル書き込み許可。
// - `SpecializedMeshPipelineError` (bevy_render::render_resource): 特殊化失敗エラー。
// - `commands.insert_resource(...)` (bevy_ecs::system::Commands): リソース挿入。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_render_phase.rs` のモジュール宣言を差し替え:
//
//    mod descriptor_annotated;   // 追加
//    // mod descriptor;          // 削除またはコメントアウト
//
// 2. 同じく `src/custom_render_phase.rs` の `use` 文を差し替え:
//
//    use descriptor_annotated::{StencilPipeline, init_stencil_pipeline;}
//
// 3. 元の `descriptor.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
