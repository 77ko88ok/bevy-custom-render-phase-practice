use bevy_custom_render_phase_practice::*;

use super::phase_item_annotated::Stencil3d;

// ============================================================================
// custom_draw_system_annotated.rs
// made by neotron 3.5 super VL
//
// Bevy 0.20 対応。カスタムレンダーフェーズ（ステンシルパス）を描画する
// システム `custom_draw_system` の引数を減らし、処理の意図をわかりやすく
// するための注釈付き実装ファイルです。
//
// このファイルは `src/custom_render_phase/` ディレクトリ内の
// `custom_draw_system.rs` と同じ階層に配置します。元のファイルを
// 直接編集せず、学習・比較用の参考実装として保持します。
//
// 実際にビルドに組み込む場合は、親モジュール
// (`src/custom_render_phase.rs`) に `mod custom_draw_system_annotated;`
// を追加し、必要に応じて `custom_draw_system.rs` と入れ替えてください。
//
// ============================================================================
// 引数削減の手法について
// ============================================================================
//
// Bevy の ECS システム関数では、関数の引数ごとに個別のシステムパラメータ
// (World, Query, Res, RenderContext など) を指定します。引数が増えると
// clippy::too_many_arguments が検知されやすくなり、シグネチャも読みにくく
// なります。
//
// 引数を減らす代表的な手法は `#[derive(SystemParam)]` で関連するパラメータを
// 1 つの構造体にまとめることですが、**Bevy 0.20 ではこの derive マクロが
// `'w: 'static` を要求するため、`ViewQuery<'w, ...>`、`Res<'w, ...>`、
// `RenderContext<'w, 's>` のような借用ライフタイムを持つ型と併用できません。**
//
// 本ファイルでは、Bevy 0.20 で実際に動作する以下の手法を採用しています:
//
//   引数 4 個 (world, view, stencil_phases, ctx) → 引数 3 個 (world, view, ctx)
//
// `stencil_phases: Res<ViewSortedRenderPhases<Stencil3d>>` を関数引数から外し、
// 関数内で `world.resource::<ViewSortedRenderPhases<Stencil3d>>()` により取得
// します。これによりシステムパラメータの数を 1 つ減らせます。
//
// `world: &World` は `SortedRenderPhase::render` がメッシュデータ等の参照に
// 必要なため外せず、`view: ViewQuery<...>` と `mut ctx: RenderContext` は
// Bevy のシステムパラメータとして個別に注入される必要があるため外せません。
//
// ============================================================================

/// ステンシルカスタムレンダーフェーズを描画するシステム。
///
/// メインの不透明パス (`main_opaque_pass_3d`) の後に実行され、
/// カメラごとにステンシルフェーズに登録されたメッシュを描画します。
///
/// 引数は 3 つだけ:
///   1. `world: &World`   - メインワールドへの読み取り専用参照。
///                          `SortedRenderPhase::render` がメッシュデータ等の
///                          参照に使用します。`ViewSortedRenderPhases`
///                          リソースの取得にも使用します。
///   2. `view: ViewQuery<...>` - 現在処理中のビューに紐づくコンポーネント
///                          を取得するクエリ。ビューエンティティ、カメラ、
///                          ビュー情報、レンダーターゲット、解像度オーバーライド
///                          を含みます。
///   3. `mut ctx: RenderContext` - レンダーコマンドエンコーダとレンダーデバイス
///                          へのアクセスを提供するコンテキスト。
///                          `begin_tracked_render_pass` でレンダーパスを開始
///                          するために使用します。
///
/// 元のシグネチャ:
///   pub fn custom_draw_system(
///       world: &World,
///       view: ViewQuery<(...)>,
///       stencil_phases: Res<ViewSortedRenderPhases<Stencil3d>>,
///       mut ctx: RenderContext,
///   )
///
/// から引数を 4 個 → 3 個に削減しました。`stencil_phases` は関数内で
/// `world.resource()` から取得するように変更しています。
pub fn custom_draw_system(
    world: &World,
    view: ViewQuery<(
        &ExtractedCamera,
        &ExtractedView,
        &ViewTarget,
        Option<&MainPassResolutionOverride>,
    )>,
    mut ctx: RenderContext,
) {
    // ---------------------------------------------------------------
    // 1. ビューエンティティとカメラ・ビュー・ターゲット情報の取得
    // ---------------------------------------------------------------
    //
    // view.entity() で、現在処理中のビューエンティティ (Entity) を取得します。
    // ViewQuery は内部で `CurrentView` リソースを参照し、レンダー中の
    // ビューエンティティを返します。このエンティティはレンダーフェーズの
    // 識別子としても使用されます。
    let view_entity = view.entity();

    // ViewQuery::into_inner() でクエリから取得したコンポーネントのタプルを
    // 分解し、各変数に束縛します。
    //
    //   camera:      &ExtractedCamera   - カメラの設定。ビューポート情報などを保持。
    //   extracted_view: &ExtractedView - 抽出済みビュー情報。
    //                                      retained_view_entity (このビューの一意 ID) 等を含む。
    //   target:      &ViewTarget        - このビューに紐づくレンダーターゲット。
    //                                     描画先のテクスチャ情報を持つ。
    //   resolution_override: Option<&MainPassResolutionOverride>
    //                                     - メインパス解像度オーバーライド (オプション)。
    //                                       カメラの解像度を上書きする設定。
    let (camera, extracted_view, target, resolution_override) = view.into_inner();

    // ---------------------------------------------------------------
    // 2. このビューに対応するステンシルフェーズを取得
    // ---------------------------------------------------------------
    //
    // 元の実装では `stencil_phases: Res<ViewSortedRenderPhases<Stencil3d>>` を
    // 関数引数として受け取っていましたが、引数削減のためここでは
    // `world.resource::<ViewSortedRenderPhases<Stencil3d>>()` でリソースを
    // 取得します。
    //
    // `ViewSortedRenderPhases<Stencil3d>` は内部的に
    // `HashMap<RetainedViewEntity, SortedRenderPhase<Stencil3d>>` を持ちます。
    //
    // `extracted_view.retained_view_entity` でこのビューに紐づく
    // `SortedRenderPhase<Stencil3d>` を引きます。
    //
    // 存在しなければ (このビューにステンシル描画対象が登録されていない)
    // 早期リターンし、描画をスキップします。
    let stencil_phases = world.resource::<ViewSortedRenderPhases<Stencil3d>>();
    let Some(stencil_phase) = stencil_phases.get(&extracted_view.retained_view_entity) else {
        return;
    };

    // ---------------------------------------------------------------
    // 3. レンダーパスを開始
    // ---------------------------------------------------------------
    //
    // RenderContext::begin_tracked_render_pass で、WGPU のレンダーパスを
    // 開始し、`TrackedRenderPass` を取得します。
    // 以降、コマンドはこのパス経由で GPU に記録されます。
    //
    // `RenderPassDescriptor` の各フィールド:
    //
    //   label: Some("stencil pass")
    //       - デバッグ用ラベル。プロファイラ等でこのパスを識別する際に使用。
    //
    //   color_attachments: &[Some(target.get_color_attachment())]
    //       - カラーアタッチメント (描画先) のリスト。
    //       このサンプルでは `ViewTarget` のカラーアタッチメントに直接
    //         書き込みます。
    //       カスタムテクスチャに書き込んで、後続パスでカスタムエフェクト
    //         (ポストプロセス等) に使用することも可能です。
    //
    //   depth_stencil_attachment: None
    //       - 深度/ステンシルアタッチメント。
    //       このサンプルでは深度バッファをバインドしないため `None`。
    //       実際のステンシル処理が必要な場合はここに深度テクスチャを指定します。
    //
    //   timestamp_writes: None
    //       - GPU タイムスタンプ書き込み設定。今回は使用しないため `None`。
    //
    //   occlusion_query_set: None
    //       - オクルージョンクエリーセット。今回は使用しないため `None`。
    //
    //   multiview_mask: None
    //       - マルチビュー (VR 等) 用マスク。今回は使用しないため `None`。
    let mut render_pass = ctx.begin_tracked_render_pass(
        RenderPassDescriptor {
            label: Some("stencil pass"),
            color_attachments: &[Some(target.get_color_attachment())],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        }
    );

    // ---------------------------------------------------------------
    // 4. ビューポートの設定
    // ---------------------------------------------------------------
    //
    // カメラのビューポートと解像度オーバーライドから、描画領域 (ビューポート)
    // を計算し、レンダーパスに設定します。
    //
    // `Viewport::from_viewport_and_override` は `Option<Viewport>` を返します。
    // ビューポートが有効な場合のみ `Some` を返すため、`if let` で適用します。
    //
    //   camera.viewport.as_ref():  Option<&Viewport> (カメラのビューポート設定)
    //   resolution_override:      Option<&MainPassResolutionOverride> (解像度上書き)
    if let Some(viewport) = Viewport::from_viewport_and_override(
        camera.viewport.as_ref(),
        resolution_override
    ) {
        render_pass.set_camera_viewport(&viewport);
    }

    // ---------------------------------------------------------------
    // 5. フェーズの描画コマンドを一括実行
    // ---------------------------------------------------------------
    //
    // `SortedRenderPhase::render` で、このフェーズに登録されたすべての
    // `PhaseItem` (`Stencil3d`) の描画コマンドをレンダーパスにエンコードします。
    //
    // 引数:
    //   &mut render_pass - 描画コマンドを記録するレンダーパス。
    //   world            - メインワールド。メッシュデータやマテリアルなど、
    //                      描画に必要なリソースの参照に使用されます。
    //   view_entity      - 現在のビューエンティティ。ビュー固有の状態を
    //                      引数として描画関数に渡す際に使用されます。
    //
    // 戻り値は `Result<(), DrawError>`。エラーがあればログに出力して
    // 続行します (致命的ではないためパニックさせません)。
    if let Err(err) = stencil_phase.render(&mut render_pass, world, view_entity) {
        error!("Error encountered while rendering the stencil phase {err:?}");
    }

    // `render_pass` はここでドロップされ、レンダーパスが終了して
    // コマンドエンコーダにコミットされます。
}

// ============================================================================
// 補足: `#[derive(SystemParam)]` を使う場合 (Bevy 0.20 での制約)
// ============================================================================
//
// Bevy 0.20 では `#[derive(SystemParam)]` が `'w: 'static` を要求するため、
// 以下のようなコードはコンパイルエラーになります:
//
//   #[derive(SystemParam)]
//   struct StencilDrawParams<'w, 's> {
//       view: ViewQuery<'w, 's, (...)>,
//       stencil_phases: Res<'w, ViewSortedRenderPhases<Stencil3d>>,
//       ctx: RenderContext<'w, 's>,
//   }
//
// エラー: lifetime `'w` requires that `'w` must outlive `'static`
//
// このため、Bevy 0.20 では `#[derive(SystemParam)]` で引数をまとめる手法が
// 使えないケースがあります。その場合は、本ファイルのように
// `world.resource::<T>()` でリソースを関数内取得することで引数を 1 つずつ
// 減らす方法を検討してください。
//
// Bevy 0.21 以降や、すべてのフィールドが 'static な型のみで構成される
// 構造体では `#[derive(SystemParam)]` が使用可能です。
//
// ============================================================================
// 補足: このファイルを実際にビルドに組み込む場合
// ============================================================================
//
// 1. `src/custom_render_phase.rs` のモジュール宣言リストに追加:
//
//    mod custom_draw_system_annotated;
//
// 2. `custom_render_phase.rs` 内で `custom_draw_system::custom_draw_system` を
//    使用している箇所 (Plugin::build の add_systems 部分) を、
//    `custom_draw_system_annotated::custom_draw_system` に差し替えます:
//
//        .add_systems(
//            Core3d,
//            custom_draw_system_annotated
//                .after(main_opaque_pass_3d)
//                .in_set(Core3dSystems::MainPass),
//        )
//
// 3. 元の `custom_draw_system.rs` は削除またはコメントアウトし、
//    重複定義を避けてください。
//
// ============================================================================
