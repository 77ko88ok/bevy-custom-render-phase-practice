use bevy_custom_render_phase_practice::*;

use super::phase_item::Stencil3d;

// render pathを構築して、stencil phaseを描画する
pub fn custom_draw_system(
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

    let mut render_pass = ctx.begin_tracked_render_pass(
        RenderPassDescriptor {
            label: Some("stencil pass"),
            // このサンプルではViewTargetのカラーアタッチメントに直接書き込む
            // カスタムテクスチャに買い込んで、後続パスでカスタムエフェクトに使用することもある
            color_attachments: &[Some(target.get_color_attachment())],
            // このサンプルでは、depth bafferをバインドしない
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        }
    );

    // camera view portの設定
    if let Some(viewport) = Viewport::from_viewport_and_override(
        camera.viewport.as_ref(),
        resolution_override
    ) {
        render_pass.set_camera_viewport(&viewport);
    }

    // エラー処理しながら、render phaseの描画コマンドを一括実行する
    if let Err(err) = stencil_phase.render(&mut render_pass, world, view_entity) {
        error!("Error encounterd while rendering the stancil phase {err:?}");
    }

}