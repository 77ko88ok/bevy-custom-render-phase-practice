use bevy_custom_render_phase_practice::*;

// Bevyのレンダリングコマンド
// タプル型エイリアス

pub type DrawMesh3dStencil = (
    
    SetItemPipeline,              // パイプラインをレンダーパスに設定
    SetMeshViewBindGroup<0>,      // グループ0にバインディング
    SetMeshViewEmptyBindGroup<1>, // グループ1に空のバインディング
    SetMeshBindGroup<2>,          // グループ2にMeshバインディング
    DrawMesh,                     // メッシュドローをコール
);

// custom render phaseで描画するentityごとのデータ構造体
// ViewSortedRenderPhaseで必要になる
pub struct Stencil3d {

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

// PhaseItemのトレイト
// custom_phase_item参照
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

// キャッシュされたパイプラインフェーズアイテムのトレイト
impl CachedRenderPipelinePhaseItem for Stencil3d {
    #[inline]
    fn cached_pipeline(&self) -> CachedRenderPipelineId {
        self.pipeline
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
