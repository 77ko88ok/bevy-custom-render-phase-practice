use bevy_custom_render_phase_practice::*;

use super::phase_item_annotated::Stencil3d;

// ============================================================================
// extract_camera_phases_annotated.rs
// made by neotron 3.5 super VL
//
// Bevy 0.20 対応。カメラごとのレンダーフェーズ抽出システム
// `extract_camera_phases` を注釈付きで解説したファイルです。
//
// このファイルは `src/custom_render_phase/extract_camera_phases.rs` と同じ
// 階層に配置します。元のファイルを直接編集せず、学習・比較用の参考実装
// として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール
// (`src/custom_render_phase.rs`) に `mod extract_camera_phases_annotated;` を
// 追加し、`mod extract_camera_phases;` を削除（またはコメントアウト）して
// 重複定義を避けてください。
//
// ============================================================================

/// ----------------------------------------------------------------------------
/// 概要
///
/// `extract_camera_phases` は `ExtractSchedule` で実行されるシステムです。
/// メインワールドのアクティブな `Camera3d` を走査し、レンダーワールドの
/// `ViewSortedRenderPhases<Stencil3d>` に対して、ビューごとのフェーズ
/// バッファをフレーム初期化・クリーンアップします。
///
/// Bevy のパイプライン化レンダラーでは、メインワールドのカメラ情報が
/// `Extract` によりレンダーワールドへ抽出され、そこから `RetainedViewEntity`
/// (ビューの固有ID) が生成されます。この ID をキーに `ViewSortedRenderPhases`
/// 内の `SortedRenderPhase<Stencil3d>` を毎フレーム準備します。
///
/// カメラごとのステンシルフェーズ抽出システム。
///
/// `ExtractSchedule` で実行され、メインワールドの `Camera3d` から
///  レンダーワールド側のフェーズバッファを準備します。
pub fn extract_camera_phases(
    // 変更可能な `ViewSortedRenderPhases<Stencil3d>` リソース。
    // `bevy_render::render_phase::ViewSortedRenderPhases` は、
    // `HashMap<RetainedViewEntity, SortedRenderPhase<Stencil3d>>` を内部に持ち、
    // すべてのビューに対するステンシルフェーズを管理します。
    // `ResMut` により読み書き可能なシステムパラメータとして注入されます。
    mut stencil_phases: ResMut<ViewSortedRenderPhases<Stencil3d>>,
    // 抽出されたカメラクエリ。
    // `Extract<Query<(Entity, &Camera), With<Camera3d>>>` は、メインワールドの
    // アクティブな `Camera3d` エンティティと `Camera` コンポーネントを
    // レンダーワールド用に抽出（抽出スケジュール用にスナップショット化）します。
    // `Extract` は `ExtractSchedule` 専用のシステムパラメータで、メインワールド
    // の変更を安全にレンダーワールドへ反映するために使用されます。
    cameras: Extract<Query<(Entity, &Camera), With<Camera3d>>>,
    // 今回のフレームで生存しているビューの `RetainedViewEntity` を保持する
    // ローカル状態。`Local<HashSet<RetainedViewEntity>>` により、システム呼び出し
    // 間で値を保持しつつ、毎フレーム先頭で `clear()` して使い回します。
    mut live_entities: Local<HashSet<RetainedViewEntity>>,
) {
    // まず、前フレームの生存ビュー情報をクリアします。
    live_entities.clear();

    // メインワールドのアクティブカメラを1つずつ処理します。
    for (main_entity, camera) in &cameras {
        // カメラが非アクティブ（is_active == false）の場合はスキップします。
        if !camera.is_active {
            continue;
        }

        // メインカメラの `RetainedViewEntity` を生成します。
        // `RetainedViewEntity::new(main_entity.into(), None, 0)` は、
        //  メインワールドエンティティ -> `MainEntity` への変換、
        //  サブビューインデックス（ここでは常に0、単一ビューを想定）、
        //  を用いてビュー固有のIDを作成します。
        let retained_view_entity = RetainedViewEntity::new(main_entity.into(), None, 0);

        // このビュー用のフェーズバッファを今回のフレーム用に準備します。
        // `ViewSortedRenderPhases::prepare_for_new_frame` は、
        // `HashMap` 内に該当 `RetainedViewEntity` のエントリがなければ
        // 新しい `SortedRenderPhase<Stencil3d>` を作成し、既存なら
        // フレーム開始前の状態にリセットします。
        // Bevy 0.20 では `prepare_for_new_frame(retained_view_entity)` と、
        // 引数は 1 つだけ（binned 版とは異なり `gpu_preprocessing` 引数は不要）。
        stencil_phases.prepare_for_new_frame(retained_view_entity);

        // 今回生存しているビューとして登録します。
        live_entities.insert(retained_view_entity);
    }

    // アクティブでなくなったビュー（前フレームは存在したが今回はカメラが
    // 無効化・削除されたビュー）のクリーンアップを行います。
    // `ViewSortedRenderPhases::retain` は、指定したプレディケートを満たす
    // エントリのみを残し、それ以外を削除します。これにより古いビューの
    // フェーズバッファが自動的に除去され、メモリリークを防ぎます。
    //
    // `retain` のクロージャ引数 `(camera_entity, _)` は
    // `(RetainedViewEntity, &mut SortedRenderPhase<Stencil3d>)` です。
    stencil_phases.retain(|camera_entity, _| live_entities.contains(camera_entity));
}

// ============================================================================
// 補足: Bevy 0.20 における主なAPIと役割
// ============================================================================
//
// - `ExtractSchedule` (bevy_render): メインワールドからレンダーワールドへ
//   データを抽出する専用スケジュール。`extract_camera_phases` はここに登録。
// - `Extract<Q>` (bevy_render::extract_component): ExtractSchedule 用のクエリ
//   パラメータ。メインワールドのデータをスナップショット化して抽出。
// - `ViewSortedRenderPhases<I>` (bevy_render::render_phase):
//   `HashMap<RetainedViewEntity, SortedRenderPhase<I>>` を内部に持つリソース。
//   すべてのビューに対するソート型フェーズを管理。
// - `ViewSortedRenderPhases::prepare_for_new_frame(retained_view_entity)`:
//   ビュー用フェーズバッファをフレーム初期化（Bevy 0.20 は引数1つ）。
// - `ViewSortedRenderPhases::retain(predicate)`:
//   プレディケートを満たさないビューのフェーズを削除（クリーンアップ）。
// - `RetainedViewEntity` (bevy_render::view): ビュー（カメラ）の固有ID。
//   `RetainedViewEntity::new(main_entity, subview_index, view_index)` で生成。
// - `Local<T>` (bevy_ecs::system): システム呼び出し間で状態を保持する
//   システムパラメータ。毎フレーム自動リセットはされず、手動で `clear` 等を行う。
// - `HashSet` (bevy::platform::collections): プラットフォーム共通のHashSet。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_render_phase.rs` のモジュール宣言を差し替え:
//
//    mod extract_camera_phases_annotated;   // 追加
//    // mod extract_camera_phases;          // 削除またはコメントアウト
//
// 2. `use extract_camera_phases::extract_camera_phases;` は
//    `use extract_camera_phases_annotated::extract_camera_phases;` に差し替えます。
//
// 3. 元の `extract_camera_phases.rs` はディスク上に残しておき、参照用として比較に使ってください。
//
// ============================================================================
