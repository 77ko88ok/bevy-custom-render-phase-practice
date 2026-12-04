**bevy_camera > camera > Camera**

# Module: camera::Camera

## Contents

**Functions**

- [`logical_target_size`](#logical_target_size) - The full logical size of this camera's [`RenderTarget`], ignoring custom `viewport` configuration.
- [`logical_viewport_size`](#logical_viewport_size) - The logical size of this camera's viewport. If the `viewport` field is set to [`Some`], this
- [`ndc_to_world`](#ndc_to_world) - Given a position in Normalized Device Coordinates,
- [`physical_target_size`](#physical_target_size) - The full physical size of this camera's [`RenderTarget`] (in physical pixels),
- [`physical_viewport_size`](#physical_viewport_size) - The physical size of this camera's viewport (in physical pixels).
- [`viewport_to_world`](#viewport_to_world) - Returns a ray originating from the camera, that passes through everything beyond `viewport_position`.
- [`world_to_ndc`](#world_to_ndc) - Given a point in world space, use the camera's viewport to compute the Normalized Device Coordinates of the point.
- [`world_to_viewport`](#world_to_viewport) - Given a position in world space, use the camera to compute the viewport-space coordinates.

---

## bevy_camera::camera::Camera::logical_target_size

*Function*

The full logical size of this camera's [`RenderTarget`], ignoring custom `viewport` configuration.
Note that if the `viewport` field is [`Some`], this will not represent the size of the rendered area.
For logic that requires the size of the actually rendered area, prefer [`Camera::logical_viewport_size`].

```rust
fn logical_target_size(self: &Self) -> Option<Vec2>
```



## bevy_camera::camera::Camera::logical_viewport_size

*Function*

The logical size of this camera's viewport. If the `viewport` field is set to [`Some`], this
will be the size of that custom viewport. Otherwise it will default to the full logical size
of the current [`RenderTarget`].
 For logic that requires the full logical size of the
[`RenderTarget`], prefer [`Camera::logical_target_size`].

Returns `None` if either:
- the function is called just after the `Camera` is created, before `camera_system` is executed,
- the [`RenderTarget`] isn't correctly set:
  - it references the [`PrimaryWindow`](RenderTarget::Window) when there is none,
  - it references a [`Window`](RenderTarget::Window) entity that doesn't exist or doesn't actually have a `Window` component,
  - it references an [`Image`](RenderTarget::Image) that doesn't exist (invalid handle),
  - it references a [`TextureView`](RenderTarget::TextureView) that doesn't exist (invalid handle).

```rust
fn logical_viewport_size(self: &Self) -> Option<Vec2>
```



## bevy_camera::camera::Camera::ndc_to_world

*Function*

Given a position in Normalized Device Coordinates,
use the camera's viewport to compute the world space position.

The input is expected to be in NDC: `x` and `y` in the range `[-1.0, 1.0]`, and `z` in `[0.0, 1.0]`
(with `z = 0.0` at the far plane and `z = 1.0` at the near plane).
The returned value is a position in world space (your game's world units) and is not limited to `[-1.0, 1.0]`.
To convert from a viewport position to world space, you should use
[`viewport_to_world`](Self::viewport_to_world).

Returns `None` if the `camera_transform`, the `ndc_point`, or the projection matrix defined by
[`Projection`](super::projection::Projection) contain `NAN`.

# Panics

Will panic if the projection matrix is invalid (has a determinant of 0) and `glam_assert` is enabled.

```rust
fn ndc_to_world<V>(self: &Self, camera_transform: &GlobalTransform, ndc_point: V) -> Option<V>
```



## bevy_camera::camera::Camera::physical_target_size

*Function*

The full physical size of this camera's [`RenderTarget`] (in physical pixels),
ignoring custom `viewport` configuration.
Note that if the `viewport` field is [`Some`], this will not represent the size of the rendered area.
For logic that requires the size of the actually rendered area, prefer [`Camera::physical_viewport_size`].

```rust
fn physical_target_size(self: &Self) -> Option<UVec2>
```



## bevy_camera::camera::Camera::physical_viewport_size

*Function*

The physical size of this camera's viewport (in physical pixels).
If the `viewport` field is set to [`Some`], this
will be the size of that custom viewport. Otherwise it will default to the full physical size of
the current [`RenderTarget`].
For logic that requires the full physical size of the [`RenderTarget`], prefer [`Camera::physical_target_size`].

```rust
fn physical_viewport_size(self: &Self) -> Option<UVec2>
```



## bevy_camera::camera::Camera::viewport_to_world

*Function*

Returns a ray originating from the camera, that passes through everything beyond `viewport_position`.

The resulting ray starts on the near plane of the camera.

If the camera's projection is orthographic the direction of the ray is always equal to `camera_transform.forward()`.

To get the world space coordinates with Normalized Device Coordinates, you should use
[`ndc_to_world`](Self::ndc_to_world).

# Example
```no_run
# use bevy_window::Window;
# use bevy_ecs::prelude::{Single, IntoScheduleConfigs};
# use bevy_transform::prelude::{GlobalTransform, TransformSystems};
# use bevy_camera::Camera;
# use bevy_app::{App, PostUpdate};
#
fn system(camera_query: Single<(&Camera, &GlobalTransform)>, window: Single<&Window>) {
    let (camera, camera_transform) = *camera_query;

    if let Some(cursor_position) = window.cursor_position()
        // Calculate a ray pointing from the camera into the world based on the cursor's position.
        && let Ok(ray) = camera.viewport_to_world(camera_transform, cursor_position)
    {
        println!("{ray:?}");
    }
}

# let mut app = App::new();
// Run the system after transform propagation so the camera's global transform is up-to-date.
app.add_systems(PostUpdate, system.after(TransformSystems::Propagate));
```

# Panics

Will panic if the camera's projection matrix is invalid (has a determinant of 0) and
`glam_assert` is enabled (see [`ndc_to_world`](Self::ndc_to_world).

```rust
fn viewport_to_world(self: &Self, camera_transform: &GlobalTransform, viewport_position: Vec2) -> Result<Ray3d, ViewportConversionError>
```



## bevy_camera::camera::Camera::world_to_ndc

*Function*

Given a point in world space, use the camera's viewport to compute the Normalized Device Coordinates of the point.

When the point is within the viewport the values returned will be between -1.0 (bottom left) and 1.0 (top right)
on the X and Y axes, and between 0.0 (far) and 1.0 (near) on the Z axis.
To get the coordinates in the render target's viewport dimensions, you should use
[`world_to_viewport`](Self::world_to_viewport).

Returns `None` if the `camera_transform`, the `world_position`, or the projection matrix defined by
[`Projection`](super::projection::Projection) contain `NAN`.

# Panics

Will panic if the `camera_transform` contains `NAN` and the `glam_assert` feature is enabled.

```rust
fn world_to_ndc<V>(self: &Self, camera_transform: &GlobalTransform, world_point: V) -> Option<V>
```



## bevy_camera::camera::Camera::world_to_viewport

*Function*

Given a position in world space, use the camera to compute the viewport-space coordinates.

To get the coordinates in Normalized Device Coordinates, you should use
[`world_to_ndc`](Self::world_to_ndc).

# Panics

Will panic if `glam_assert` is enabled and the `camera_transform` contains `NAN`
(see [`world_to_ndc`][Self::world_to_ndc]).

```rust
fn world_to_viewport(self: &Self, camera_transform: &GlobalTransform, world_position: Vec3) -> Result<Vec2, ViewportConversionError>
```



