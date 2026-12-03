use bevy_custom_render_phase_practice::*;

use super::phase_item::Stencil3d;

// カメラごとのフェーズ抽出システム
// メインワールドから抽出してレンダーワールドにリソースを追加する

pub fn extract_camera_phases(
    mut stencil_phases: ResMut<ViewSortedRenderPhases<Stencil3d>>,
    cameras: Extract<Query<(Entity, &Camera), With<Camera3d>>>,
    mut live_entities: Local<HashSet<RetainedViewEntity>>,
) {
    live_entities.clear();

    for (main_entity, camera) in &cameras {
        if !camera.is_active {
            continue;
        }

        // メインカメラのRetrainedViewEntityを生成する
        // 最初のsubviewing index 0を使用
        let retained_view_entity = RetainedViewEntity::new(main_entity.into(), None, 0);

        stencil_phases.prepare_for_new_frame(retained_view_entity);

        live_entities.insert(retained_view_entity);

    }

    // アクティブでなくなったビューのクリーンアップ
    stencil_phases.retain(|camera_entity, _| live_entities.contains(camera_entity));
    
}