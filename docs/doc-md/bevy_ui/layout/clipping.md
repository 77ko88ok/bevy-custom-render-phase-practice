**bevy_ui > layout > clipping**

# Module: layout::clipping

## Contents

**Functions**

- [`update_clipping_system`](#update_clipping_system) - Updates clipping for all nodes

---

## bevy_ui::layout::clipping::update_clipping_system

*Function*

Updates clipping for all nodes

```rust
fn update_clipping_system(commands: bevy_ecs::Commands, root_nodes: crate::UiRootNodes, node_query: bevy_ecs::Query<(&crate::Node, &crate::ComputedNode, &crate::ui_transform::UiGlobalTransform, Option<& mut crate::CalculatedClip>, bevy_ecs::query::Has<crate::OverrideClip>, bevy_ecs::query::Has<crate::FixedNode>)>, ui_children: crate::UiChildren)
```



