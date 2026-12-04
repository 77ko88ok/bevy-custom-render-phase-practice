**bevy_ui_render > clipping**

# Module: clipping

## Contents

**Functions**

- [`clip_polygon`](#clip_polygon) - Clips a polygon using the [Sutherland-Hodgman](https://en.wikipedia.org/wiki/Sutherland-Hodgman_algorithm)

---

## bevy_ui_render::clipping::clip_polygon

*Function*

Clips a polygon using the [Sutherland-Hodgman](https://en.wikipedia.org/wiki/Sutherland-Hodgman_algorithm)
algorithm and interpolates the attribute values.

# Arguments
* `clip` - The clipping regions to apply. If `None`, the input polygon is returned unchanged.
* `vertices` - The polygon vertices and associated attribute values. The vertices should be in boundary order (either direction), forming a convex polygon.
* `interpolate` - Interpolates attribute values for new vertices at clip intersections.

Returns the resulting clipped polygon as a list of vertices forming a triangle fan.

```rust
fn clip_polygon<T, impl Fn(T, T, f32) -> T + Copy>(clip: Option<&bevy_ui::CalculatedClip>, vertices: &[(bevy_math::Vec2, T)], interpolate: impl Trait) -> smallvec::SmallVec<[(bevy_math::Vec2, T); 16]>
```



