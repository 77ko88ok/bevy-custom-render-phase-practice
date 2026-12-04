**bevy_ui > update**

# Module: update

## Contents

**Functions**

- [`propagate_ui_target_cameras`](#propagate_ui_target_cameras)

---

## bevy_ui::update::propagate_ui_target_cameras

*Function*

```rust
fn propagate_ui_target_cameras(commands: bevy_ecs::Commands, default_ui_camera: crate::DefaultUiCamera, ui_scale: bevy_ecs::Res<crate::UiScale>, camera_query: bevy_ecs::Query<&bevy_camera::Camera>, target_camera_query: bevy_ecs::Query<&crate::UiTargetCamera>, ui_root_nodes: crate::UiRootNodes, ui_children: crate::UiChildren, propagate_query: bevy_ecs::Query<bevy_ecs::entity::Entity, bevy_ecs::Or<(bevy_ecs::With<bevy_app::Propagate<crate::ComputedUiTargetCamera>>, bevy_ecs::With<bevy_app::Propagate<crate::ComputedUiRenderTargetInfo>>)>>)
```



