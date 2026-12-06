use bevy_custom_render_phase_practice::*;

use super::descriptor_annotated::StencilPipeline;

// ============================================================================
// getbatch_annotated.rs
// made by neotron 3.5 super VL
//
// Bevy 0.20 対応。バッチデータ取得用トレイト `GetBatchData` および
// `GetFullBatchData` の `StencilPipeline` 向け実装を注釈付きで解説した
// ファイルです。
//
// このファイルは `src/custom_render_phase/getbatch.rs` と同じ階層に
// 配置します。元のファイルを直接編集せず、学習・比較用の参考実装
// として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール
// (`src/custom_render_phase.rs`) に `mod getbatch_annotated;` を追加し、
// `mod getbatch;` を削除（またはコメントアウト）して重複定義を避けてください。
//
// ============================================================================

// ----------------------------------------------------------------------------
// 概要
//
// `StencilPipeline` は `bevy_render::batching::gpu_preprocessing` モジュールが
// 提供する 2 つのトレイトを実装します。これにより、Bevy の統合バッチ処理
// および GPU プレプロセッシング機構と連携し、メッシュインスタンスの
// 変換データ（`MeshUniform`）や間接描画パラメータを効率的に GPU バッファ
// へ転送できます。
//
//  1. `GetBatchData`  - CPU側でユニフォームバッファを構築するモード
//                      (`RenderMeshInstances::CpuBuilding`) で使用。
//  2. `GetFullBatchData` - GPU側バッファ構築 / MDI (Multi Draw Indirect) モード
//                        (`RenderMeshInstances::GpuBuilding`) で使用。
//
// どちらのモードで動作するかは、レンダーアプリの `GpuPreprocessingSupport`
// リソースおよび `RenderMeshInstances` の状態によります。本サンプルでは両方
// を実装し、どちらのモードでも正しく動作するようにしています。

// ============================================================================
// GetBatchData トレイトの実装
// ============================================================================

/// `GetBatchData` は、CPU側ビルドモードにおいて、1 つのフェーズアイテムに
/// 対応するバッチデータ（ユニフォームバッファに書き込むデータ）を取得する
/// トレイトです。
///
/// `batch_and_prepare_sorted_render_phase`（`RenderSystems::PrepareResources`）
/// から呼ばれ、`MeshUniform` を生成して `BatchedInstanceBuffers` に書き込む
/// ために使用されます。
impl GetBatchData for StencilPipeline {
    /// システムパラメータの型。
    /// `SRes<T>` は「システムパラメータとして注入可能なリソース参照」を表す
    /// ライフタイム非依存のラッパー（`bevy::ecs::system::lifetimeless::SRes`）です。
    /// ここではレンダーメッシュインスタンスとメッシュアロケータを参照します。
    type Param = (SRes<RenderMeshInstances>, SRes<MeshAllocator>);

    /// バッチセット比較データの型。
    /// 異なる `AssetId<Mesh>` を持つメッシュは同じバッチセットにまとめられないよう、
    /// メッシュアセットIDを比較キーとして使用します。
    type BatchSetCompareData = AssetId<Mesh>;

    /// バッチ比較データの型。
    /// 本サンプルではバッチ内での細かい比較キーを持たないため単位型 `()` とします。
    type BatchCompareData = ();

    /// バッファデータの型。
    /// メッシュインスタンスの変換情報を格納する `MeshUniform` です。
    type BufferData = MeshUniform;

    /// バッチデータを取得して返します。
    ///
    /// 戻り値は `(BufferData, Option<(BatchSetCompareData, BatchCompareData)>)`。
    /// 最初の要素がユニフォームデータ、2番目の要素がバッチセット/バッチ比較キーです。
    fn get_batch_data(
        (mesh_instances, mesh_allocator): &SystemParamItem<Self::Param>,
        (_entity, main_entity): (Entity, MainEntity),
    ) -> Option<(
        Self::BufferData,
        Option<(Self::BatchSetCompareData, Self::BatchCompareData)>,
    )> {
        // `RenderMeshInstances` は CpuBuilding / GpuBuilding の2種類の状態を持ちます。
        // GetBatchData は CPUビルドモードで呼ばれる想定なので、CpuBuilding でない場合は
        // エラーログを出力して None を返します。
        let RenderMeshInstances::CpuBuilding(ref mesh_instances) = **mesh_instances else {
            error!(
                "`get_batch_data` should never be called in GPU mesh uniform building mode"
            );
            return None;
        };

        // メインエンティティに対応するメッシュインスタンスを取得。
        let mesh_instance = mesh_instances.get(&main_entity)?;

        // メッシュアロケータから頂点スライスの開始インデックスを取得し、
        // 頂点バッファ内での開始位置を決定。取得できなければ 0 を使用。
        let first_vertex_index = match mesh_allocator.mesh_vertex_slice(&mesh_instance.mesh_asset_id()) {
            Some(mesh_vertex_slice) => mesh_vertex_slice.range.start,
            None => 0,
        };

        // メタデータスライス（圧縮頂点用のAABB情報等）の開始インデックスを取得。
        let metadata_index = mesh_allocator
            .mesh_metadata_slice(&mesh_instance.mesh_asset_id())
            .map(|mesh_metadata_slice| mesh_metadata_slice.range.start);

        // MeshUniform を構築。
        // 引数: transforms, first_vertex_index, material_bindings_slot,
        //       dynamic_offset, dynamic_offset2, bind_group_index, tag, metadata_index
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

        // バッチ比較キーは使用しないため None を返す。
        Some((mesh_uniform, None))
    }
}

// ============================================================================
// GetFullBatchData トレイトの実装
// ============================================================================

/// `GetFullBatchData` は、GPU側ビルドモードおよび MDI（マルチドロー
/// インダイレクト）使用時に、インデックス比較データや間接描画パラメータ
/// メタデータを構築する拡張トレイトです。
impl GetFullBatchData for StencilPipeline {
    /// バッファ入力データの型。
    /// GPUビルド時のインスタンス入力ユニフォーム (`MeshInputUniform`) です。
    type BufferInputData = MeshInputUniform;

    /// インデックスと比較データを取得します。
    ///
    /// GPUビルドモード (`RenderMeshInstances::GpuBuilding`) で呼ばれ、
    /// メッシュインスタンスの `current_uniform_index`（GPUユニフォームバッファ上の
    /// インデックス）を `NonMaxU32` で返します。また、`should_batch()` が真の場合のみ
    /// バッチセット比較キー（メッシュアセットID）を返し、バッチング可能性を判定します。
    fn get_index_and_compare_data(
        (mesh_instances, _): &SystemParamItem<Self::Param>,
        main_entity: MainEntity,
    ) -> Option<(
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

        Some((
            NonMaxU32::new(mesh_instance.gpu_specific.current_uniform_index())?,
            mesh_instance
                .should_batch()
                .then_some((mesh_instance.mesh_asset_id(), ())),
        ))
    }

    /// バインドされたバッチデータを取得します。
    ///
    /// CPUビルドモードで呼ばれ、`MeshUniform` を構築して返します。
    /// `GetBatchData::get_batch_data` とほぼ同じ構成ですが、こちらは比較キーを
    /// 返さずバッファデータのみを返します。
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

        let first_vertex_index = match mesh_allocator.mesh_vertex_slice(&mesh_instance.mesh_asset_id()) {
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

    /// 間接描画パラメータのメタデータを `UntypedPhaseIndirectParametersBuffers` に書き込みます。
    ///
    /// MDI (Multi Draw Indirect) 使用時に、GPUが間接バッファから読み出す描画コマンド
    /// のメタデータ（ベース出力インデックス、バッチセットインデックス、メッシュインデックス、
    /// インスタンス数等）を構築してバッファにセットします。
    fn write_batch_indirect_parameters_metadata(
        indexed: bool,
        base_output_index: u32,
        batch_set_index: Option<NonMaxU32>,
        indirect_parameters_buffers: &mut UntypedPhaseIndirectParametersBuffers,
        indirect_parameters_offset: u32,
    ) {
        let indirect_parameters = IndirectParametersMetadata {
            base_output_index,
            // バッチセットインデックスを u32 に変換。None（バッチング不可）は !0 (すべてビット立て) に。
            batch_set_index: match batch_set_index {
                None => !0,
                Some(batch_set_index) => u32::from(batch_set_index),
            },
            mesh_index: 0,
            early_instance_count: 0,
            late_instance_count: 0,
        };

        // インデックス描画か否かに応じて、indexed / non_indexed バッファに書き分けます。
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

    /// バインされたインデックスを取得します。
    ///
    /// 本サンプルでは特定のインデックスを返さないため `None` を返します。
    fn get_binned_index(
        _param: &SystemParamItem<Self::Param>,
        _query_item: MainEntity,
    ) -> Option<NonMaxU32> {
        None
    }
}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `GetBatchData`  (bevy_render::batching::gpu_preprocessing): CPUビルドモード用バッチデータ取得。
// - `GetFullBatchData` (bevy_render::batching::gpu_preprocessing): GPUビルド/MDI用バッチデータ取得。
// - `SRes<T>` (bevy::ecs::system::lifetimeless): ライフタイム非依存のシステムパラメータリソース参照。
// - `SystemParamItem<P>` (bevy::ecs::system): システムパラメータの展開済みアイテム参照。
// - `RenderMeshInstances` (bevy::pbr): メッシュインスタンスのCPU/GPUビルド状態を保持。
// - `MeshAllocator` (bevy::render::mesh::allocator): 頂点/メタデータスライスを管理。
// - `MeshUniform` (bevy::pbr): メッシュインスタンスのシェーダー用ユニフォームデータ。
// - `MeshInputUniform` (bevy::pbr): GPUビルド時のインスタンス入力ユニフォーム。
// - `NonMaxU32` (nonmax): u32 のうち `u32::MAX` を除外した型。インデックス表現に使用。
// - `IndirectParametersMetadata` (bevy_render::batching::gpu_preprocessing): 間接描画パラメータメタデータ。
// - `UntypedPhaseIndirectParametersBuffers` (bevy_render::batching::gpu_preprocessing): 間接パラメータバッファ。
// - `AssetId<Mesh>` (bevy::asset): メッシュアセットを一意に識別するID。
// - `SystemParamItem` は `get_batch_data` の第1引数としてタプル展開されます。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_render_phase.rs` のモジュール宣言を差し替え:
//
//    mod getbatch_annotated;   // 追加
//    // mod getbatch;          // 削除またはコメントアウト
//
// 2. 元の `getbatch.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
