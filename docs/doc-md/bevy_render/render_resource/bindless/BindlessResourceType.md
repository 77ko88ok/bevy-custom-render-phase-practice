**bevy_render > render_resource > bindless > BindlessResourceType**

# Module: render_resource::bindless::BindlessResourceType

## Contents

**Functions**

- [`binding_number`](#binding_number) - Returns the binding number for the common array of this resource type.

---

## bevy_render::render_resource::bindless::BindlessResourceType::binding_number

*Function*

Returns the binding number for the common array of this resource type.

For example, if you pass `BindlessResourceType::Texture2d`, this will
return 5, in order to match the `@group(2) @binding(5) var
bindless_textures_2d: binding_array<texture_2d<f32>>` declaration in
`bindless.wesl`.

Not all resource types have fixed binding numbers. If you call
[`Self::binding_number`] on such a resource type, it returns `None`.

Note that this returns a static reference to the binding number, not the
binding number itself. This is to conform to an idiosyncratic API in
`wgpu` whereby binding numbers for binding arrays are taken by `&u32`
*reference*, not by `u32` value.

```rust
fn binding_number(self: &Self) -> Option<&'static BindingNumber>
```



