use bevy_custom_render_phase_practice::*;

// Bevyのレンダリングコマンド
// タプル型エイリアス

type DrawMesh3dStencil = (
    
    SetItemPipeline,              // パイプラインをレンダーパスに設定
    SetMeshViewBindGroup<0>,      // グループ0にバインディング
    SetMeshViewEmptyBindGroup<1>, // グループ1に空のバインディング
    SetMeshBindGroup<2>,          // グループ2にMeshバインディング
    DrawMesh,                     // メッシュドローをコール
);

// custom render phaseで描画するentityごとのデータ構造体
// ViewSortedRenderPhaseで必要になる
struct Stencil3d {

    // viewからの距離に基づいてオブジェクトをソートする
    pub sorting_info: TransparentSortingInfo3d, 

    // ソート用の距離
    pub distance: FloatOrd,

    // メインワールドとレンダーワールドのエンティティペア
    pub entity: (Entity, MainEntity),

    // キャッシュされたrender pipeline ID
    pub pipeline: CachedRenderPipelineId,

    // 描画関数ID
    pub draw_function: DrawFunctionId,

    // バッチの範囲
    pub batch_range: Range<u32>,

    // フェーズ項目の追加インデックス
    pub extra_index: PhaseItemExtraIndex,

    // メッシュがインデックスバッファを使用しているかのフラグ
    pub indexed: bool,

}

// ソート可能なフェーズ項目 (SortedPhaseItem) トレイトの実装
impl SortedPhaseItem for Stencil3d {


    
}
