**bevy_gizmos > primitives > dim3 > Cone3dBuilder**

# Module: primitives::dim3::Cone3dBuilder

## Contents

**Functions**

- [`base_resolution`](#base_resolution) - Set the number of lines used to approximate the height of the cone geometry.
- [`height_resolution`](#height_resolution) - Set the number of lines used to approximate the height of the cone geometry.

---

## bevy_gizmos::primitives::dim3::Cone3dBuilder::base_resolution

*Function*

Set the number of lines used to approximate the height of the cone geometry.

`resolution` should be a multiple of the value passed to [`Self::height_resolution`]
for the height to connect properly with the base.

```rust
fn base_resolution(self: Self, resolution: u32) -> Self
```



## bevy_gizmos::primitives::dim3::Cone3dBuilder::height_resolution

*Function*

Set the number of lines used to approximate the height of the cone geometry.

`resolution` should be a divisor of the value passed to [`Self::base_resolution`]
for the height to connect properly with the base.

```rust
fn height_resolution(self: Self, resolution: u32) -> Self
```



