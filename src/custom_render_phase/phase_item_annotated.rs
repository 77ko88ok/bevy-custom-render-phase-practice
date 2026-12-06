use bevy_custom_render_phase_practice::*;

// ============================================================================
// phase_item_annotated.rs
// made by neotron 3.5 super VL
//
// Bevy 0.20 対応。カスタムレンダーフェーズ（ステンシルパス）の
// フェーズアイテム構造体 `Stencil3d` と、それに関連する描画コマンド
// エイリアス `DrawMesh3dStencil`、および各種トレイト実装を注釈付きで
// 解説したファイルです。
//
// このファイルは `src/custom_render_phase/phase_item.rs` と同じ階層に
// 配置します。元のファイルを直接編集せず、学習・比較用の参考実装
// として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール
// (`src/custom_render_phase.rs`) に `mod phase_item_annotated;` を追加し、
// `mod phase_item;` を削除（またはコメントアウト）して重複定義を
// 避け、`use` 文も `phase_item_annotated` 経由に差し替えてください。
//
// ============================================================================

// ----------------------------------------------------------------------------
// 描画コマンドのタプル型エイリアス
//
// Bevy のレンダーフェーズでは、1 つのフェーズアイテムを描画する際に

/// カスタムレンダーフェーズ `Stencil3d` の描画コマンドをまとめた型エイリアス。
///
/// `SortedRenderPhase::render` は登録済みの全 `PhaseItem` に対して、各アイテムが
/// 指定する「描画関数 (`DrawFunctionId`)」を実行します。描画関数は複数の
/// [`RenderCommand`](bevy_render::render_phase::RenderCommand) をタプルで合成することで
/// 構築でき、タプルの各要素がレンダーパス上で順番に実行されます。
///
/// 本サンプルでは以下のコマンドを順に実行します:
///
///   1. `SetItemPipeline`              - キャッシュ済みレンダーパイプラインをパスにバインド
///   2. `SetMeshViewBindGroup<0>`      - ビュー（カメラ）情報をバインドグループ0に設定
///   3. `SetMeshViewEmptyBindGroup<1>` - バインドグループ1に空レイアウトを設定
///   4. `SetMeshBindGroup<2>`          - メッシュ（ワールド変換等）をバインドグループ2に設定
///   5. `DrawMesh`                     - インデックス/非インデックス描画コマンドを発行
///
/// 各コマンドは `bevy_render::render_phase::RenderCommand` トレイトを実装しており、
/// タプルにまとめることで 1 つの `Draw` 関数として扱われます。
/// `Draw` 関数は `DrawFunctions<Stencil3d>` リソースに登録され、
/// `custom_draw_system` 側で `custom_draw_functions.read().id::<DrawMesh3dStencil>()` により
/// ID を取得してフェーズアイテムに紐付けます。
pub type DrawMesh3dStencil = (
    SetItemPipeline,              // パイプラインをレンダーパスに設定 (group相当)
    SetMeshViewBindGroup<0>,      // グループ0にビュー情報（ビュー・射影行列等）をバインディング
    SetMeshViewEmptyBindGroup<1>, // グループ1に空のバインディングを設定 (マテリアル未使用パス)
    SetMeshBindGroup<2>,          // グループ2にMesh（モデル行列等）をバインディング
    DrawMesh,                     // メッシュドロー (pass.draw_indexed / pass.draw) をコール
);

// ----------------------------------------------------------------------------
// フェーズアイテム構造体 Stencil3d
//
// レンダーワールド内で 1 つの描画対象（エンティティ）に対応するデータを保持し、
// `ViewSortedRenderPhases<Stencil3d>` によって管理されます。
// ソート対象のフェーズアイテムなので、`SortedPhaseItem` トレイトも実装します。

/// カスタムレンダーフェーズで描画するエンティティごとのデータ構造体。
///
/// `ViewSortedRenderPhase`（`ViewSortedRenderPhases<Stencil3d>`）に登録される
/// 項目の1つです。ソート順（カメラからの距離）やパイプラインID、描画関数ID、
/// バッチ範囲など、描画に必要な情報をすべて保持します。
pub struct Stencil3d {

    /// ビュー（カメラ）からの距離に基づいてオブジェクトをソートするための情報。
    /// `bevy::core_pipeline::core_3d::TransparentSortingInfo3d` は、不透明/半透明
    /// 3Dオブジェクトのソートに使用される位置情報（ワールド空間の中心点等）を保持します。
    ///
    /// `recalculate_sort_keys` で `view.rangefinder3d()` と併用し、実際の
    /// ソートキー（距離）に変換されます。
    pub sorting_info: TransparentSortingInfo3d,

    /// ソート用の距離。`FloatOrd` は `f32` を全順序（Total Order）で比較可能にした
    /// ラッパー型で、`NaN` を含む値でも安全にソートできます。
    /// 小さい値ほど先に描画されます（ステンシルパスでは特に順序に意味を持たせない
    /// ことも多いですが、SortedPhaseItem 実装のため定義が必要です）。
    pub distance: FloatOrd,

    /// メインワールドのエンティティ (`Entity`) とレンダーワールドのエンティティ
    /// (`MainEntity`) のペア。
    ///
    /// Bevy のパイプライン化レンダラーでは、メインワールドのゲームエンティティが
    /// `ExtractSchedule` 経由でレンダーワールドに複製（抽出）されます。このとき
    /// 両者の対応関係を保持する必要があり、`PhaseItem::entity()` / `main_entity()`
    /// でそれぞれ返します。
    pub entity: (Entity, MainEntity),

    /// キャッシュされたレンダーパイプライン ID。
    /// `SpecializedMeshPipeline::specialize` の結果として `PipelineCache` に登録され、
    /// `CachedRenderPipelineId` として取得されます。描画時に `SetItemPipeline`
    /// コマンドがこの ID から実際の `RenderPipeline` を引き当てます。
    pub pipeline: CachedRenderPipelineId,

    /// 描画関数 ID (`DrawFunctionId`)。
    /// `DrawFunctions<Stencil3d>` リソース内のどの描画関数（本サンプルでは
    /// `DrawMesh3dStencil`）を使用するかを識別します。
    pub draw_function: DrawFunctionId,

    /// バッチの範囲。1 つのドローコールで描画するインスタンスの範囲を示します。
    /// 通常は `0..1`（1インスタンス）ですが、バッチング時に複数インスタンスを
    /// まとめて描画する範囲に広げられます。
    pub batch_range: Range<u32>,

    /// フェーズ項目の追加インデックス。
    /// 動的オフセットや間接パラメータのインデックスなど、バッチ範囲に加えて
    /// 必要な付随的インデックスを格納します。本サンプルでは使用しないため
    /// `PhaseItemExtraIndex::None` とします。
    pub extra_index: PhaseItemExtraIndex,

    /// メッシュがインデックスバッファを使用しているかどうかのフラグ。
    /// `true` の場合 `pass.draw_indexed`、`false` の場合 `pass.draw` が使われます。
    /// `DrawMesh` コマンド内部およびバッチ準備処理 (`indexed`) で参照されます。
    pub indexed: bool,
}

// ----------------------------------------------------------------------------
// PhaseItem トレイトの実装
//
// `bevy_render::render_phase::PhaseItem` は、レンダーフェーズに登録される
// 1 項目が実装すべき基礎インターフェースです。

impl PhaseItem for Stencil3d {
    /// このアイテムに対応するレンダーワールドのエンティティを返します。
    #[inline]
    fn entity(&self) -> Entity {
        self.entity.0
    }

    /// このアイテムに対応するメインワールドのエンティティを返します。
    #[inline]
    fn main_entity(&self) -> MainEntity {
        self.entity.1
    }

    /// このアイテムに紐づく描画関数の ID を返します。
    #[inline]
    fn draw_function(&self) -> DrawFunctionId {
        self.draw_function
    }

    /// バッチ範囲の不変参照を返します。
    #[inline]
    fn batch_range(&self) -> &Range<u32> {
        &self.batch_range
    }

    /// バッチ範囲の可変参照を返します（バッチング時に書き換え用）。
    #[inline]
    fn batch_range_mut(&mut self) -> &mut Range<u32> {
        &mut self.batch_range
    }

    /// 追加インデックスの値を返します。
    #[inline]
    fn extra_index(&self) -> PhaseItemExtraIndex {
        self.extra_index.clone()
    }

    /// バッチ範囲と追加インデックスの可変参照のペアを返します。
    #[inline]
    fn batch_range_and_extra_index_mut(&mut self) -> (&mut Range<u32>, &mut PhaseItemExtraIndex) {
        (&mut self.batch_range, &mut self.extra_index)
    }
}

// ----------------------------------------------------------------------------
// CachedRenderPipelinePhaseItem トレイトの実装
//
// `bevy_render::render_phase::CachedRenderPipelinePhaseItem` は、パイプラインキャッシュ
// (`PipelineCache`) から高速にパイプラインを引き当てるためのマーカー的トレイトです。

impl CachedRenderPipelinePhaseItem for Stencil3d {
    /// キャッシュされたレンダーパイプライン ID を返します。
    #[inline]
    fn cached_pipeline(&self) -> CachedRenderPipelineId {
        self.pipeline
    }
}

// ----------------------------------------------------------------------------
// SortedPhaseItem トレイトの実装
//
// `bevy_render::render_phase::SortedPhaseItem` は、複数アイテムを1つのバッファに
// 集めて一度にソートするフェーズアイテム用トレイトです。半透明オブジェクトなど
// 描画順序が重要なパスで使用されます。本サンプルではステンシルパスでも
// `SortedRenderPhase` を採用しており、このトレイトを実装しています。

impl SortedPhaseItem for Stencil3d {
    /// ソートキーの型。小さい値ほど先に描画されます。
    type SortKey = FloatOrd;

    /// このアイテムのソートキー（距離）を返します。
    #[inline]
    fn sort_key(&self) -> Self::SortKey {
        self.distance
    }

    /// アイテム集合全体をソートキーに従って並べ替えます。
    ///
    /// `bevy_render::render_phase::sort_phase_system` から呼ばれ、`IndexMap`
    /// 上の各アイテムを `distance`（`FloatOrd`）で昇順にソートします。
    fn sort(items: &mut IndexMap<(Entity, MainEntity), Stencil3d, EntityHash>) {
        items.sort_by_key(|_, phase_item: &Stencil3d| phase_item.distance);
    }

    /// ビューごとのソートキーを再計算します。
    ///
    /// `view.rangefinder3d()` でビューポート・カメラに対する距離測定器を取得し、
    /// `sorting_info.sort_distance(&rangefinder)` でカメラからの距離を算出して
    /// `distance` に書き戻します。これにより、カメラ移動に合わせて描画順序が
    /// 毎フレーム更新されます。
    fn recalculate_sort_keys(
        items: &mut IndexMap<(Entity, MainEntity), Self, EntityHash>,
        view: &ExtractedView,
    ) {
        let rangefinder = view.rangefinder3d();
        for item in items.values_mut() {
            item.distance = FloatOrd(item.sorting_info.sort_distance(&rangefinder));
        }
    }

    /// このアイテムがインデックスメッシュを対象としているかを返します。
    #[inline]
    fn indexed(&self) -> bool {
        self.indexed
    }
}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `FloatOrd` (bevy::math): f32 を全順序比較可能にしたラッパー。ソートキーに使用。
// - `TransparentSortingInfo3d` (bevy::core_pipeline::core_3d): 3Dソート用位置情報。
// - `EntityHash` (bevy::ecs::entity): `IndexMap<(Entity, MainEntity), ...>` のキー用ハッシャ。
// - `MainEntity` (bevy::render::sync_world): レンダーワールド側のエンティティ識別子。
// - `PhaseItem` (bevy_render::render_phase): フェーズアイテムの基礎インターフェース。
// - `SortedPhaseItem` (bevy_render::render_phase): ソート対象フェーズアイテム用トレイト。
// - `CachedRenderPipelinePhaseItem` (bevy_render::render_phase): パイプラインキャッシュ連携用。
// - `DrawFunctionId` (bevy_render::render_phase): 描画関数を識別するID。
// - `PhaseItemExtraIndex` (bevy_render::render_phase): バッチ範囲に付随する追加インデックス。
// - `IndexMap` (indexmap): 順序保持マップ。フェーズアイテムの保持に使用。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_render_phase.rs` のモジュール宣言を差し替え:
//
//    mod phase_item_annotated;   // 追加
//    // mod phase_item;          // 削除またはコメントアウト
//
// 2. 同じく `src/custom_render_phase.rs` の `use` 文を差し替え:
//
//    use phase_item_annotated::{Stencil3d, DrawMesh3dStencil};
//
// 3. 元の `phase_item.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
