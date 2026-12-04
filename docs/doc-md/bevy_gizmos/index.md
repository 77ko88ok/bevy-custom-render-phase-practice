# bevy_gizmos

This crate adds an immediate mode drawing api to Bevy for visual debugging.

# Example
```
# use bevy_gizmos::prelude::*;
# use bevy_math::prelude::*;
# use bevy_color::palettes::basic::GREEN;
fn system(mut gizmos: Gizmos) {
    gizmos.line(Vec3::ZERO, Vec3::X, GREEN);
}
# bevy_ecs::system::assert_is_system(system);
```

See the documentation on [Gizmos](crate::gizmos::Gizmos) for more examples.

## Modules

### [`bevy_gizmos`](bevy_gizmos.md)

*1 macro, 1 trait, 17 modules, 4 structs, 6 functions*

### [`aabb`](aabb.md)

*3 structs*

### [`arcs`](arcs.md)

*2 structs*

### [`arrows`](arrows.md)

*1 struct*

### [`circles`](circles.md)

*3 structs*

### [`config`](config.md)

*1 trait, 2 enums, 7 structs*

### [`config::GizmoConfigStore`](config/GizmoConfigStore.md)

*4 functions*

### [`frustum`](frustum.md)

*4 structs*

### [`gizmos`](gizmos.md)

*5 structs*

### [`gizmos::GizmoBuffer`](gizmos/GizmoBuffer.md)

*18 functions*

### [`global`](global.md)

*1 function*

### [`grid`](grid.md)

*2 structs*

### [`primitives`](primitives.md)

*2 modules*

### [`primitives::dim2`](primitives/dim2.md)

*1 trait, 3 structs*

### [`primitives::dim3`](primitives/dim3.md)

*1 trait, 6 structs*

### [`primitives::dim3::Cone3dBuilder`](primitives/dim3/Cone3dBuilder.md)

*2 functions*

### [`retained`](retained.md)

*2 structs*

### [`rounded_box`](rounded_box.md)

*2 structs*

### [`skinned_mesh_bounds`](skinned_mesh_bounds.md)

*3 structs*

### [`stroke_text`](stroke_text.md)

*2 structs*

### [`transform_gizmo`](transform_gizmo.md)

*19 constants, 3 enums, 7 functions, 8 structs*

