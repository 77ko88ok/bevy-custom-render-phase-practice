**bevy_sprite_render > sprite_mesh > sprite_extended_material**

# Module: sprite_mesh::sprite_extended_material

## Contents

**Structs**

- [`SpriteMaterial`](#spritematerial) - Allows extending the material of a [`Sprite`] using a [`MaterialExtension2d`].
- [`SpriteMaterialPlugin`](#spritematerialplugin) - Adds the necessary systems and resources for a [`SpriteMaterial`] of type `M`.
- [`SpriteMaterialTemplate`](#spritematerialtemplate)

---

## bevy_sprite_render::sprite_mesh::sprite_extended_material::SpriteMaterial

*Struct*

Allows extending the material of a [`Sprite`] using a [`MaterialExtension2d`].

Requires adding a [`SpriteMaterialPlugin`] to function.

```
# use bevy_sprite_render::{SpriteMaterialPlugin, MaterialExtension2d, AlphaMode2d};
# use bevy_render::render_resource::AsBindGroup;
# use bevy_shader::ShaderRef;
# use bevy_asset::Asset;
# use bevy_reflect::Reflect;
# use bevy_app::App;
# use bevy_math::Vec4;
#[derive(AsBindGroup, Asset, Reflect, Clone)]
struct MySpriteMaterial {
    // Make sure to use a high enough uniform
    // to avoid colliding with the sprite's bindings
    #[uniform(20)]
    some_binding: Vec4,
}

impl MaterialExtension2d for MySpriteMaterial {
    fn vertex_shader() -> Option<ShaderRef> {
        None // Return `Some` to override the vertex shader
    }
    fn fragment_shader() -> Option<ShaderRef> {
        None // Return `Some` to override the fragment shader
    }
    fn depth_bias(&self) -> Option<f32> {
        None // Return `Some` to override the depth bias
    }
    fn alpha_mode(&self) -> Option<AlphaMode2d> {
        None // Return `Some` to override the alpha mode
    }
}

fn plugin(app: &mut App) {
    // Make sure to add the plugin!
    app.add_plugins(SpriteMaterialPlugin::<MySpriteMaterial>::default());
}
```

The fragment shader, if overridden, can import functions from `bevy_sprite_render::sprite_mesh::functions`, including:
```wesl
// Samples the sprite's final color, including the tint and alpha discard, at a given UV.
fn sample_final_color(uv: vec2<f32>, instance_index: u32) -> vec4<f32>;

// Samples the sprite's texture without tint and alpha discard at a given UV.
fn sample_sprite_texture(uv: vec2<f32>, instance_index: u32) -> vec4<f32>;

// Applies tint and alpha discard to the sprite's color.
fn get_final_color(sprite_color: vec4<f32>, instance_index: u32) -> vec4<f32>;
```

See the `sprite_material` example for a complete usage example of sprite materials.

**Generic Parameters:**
- M

**Tuple Struct**: `(bevy_asset::Handle<M>)`

**Traits:** FromTemplate

**Trait Implementations:**

- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn on_add() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn on_remove() -> ::core::option::Option<bevy_ecs::lifecycle::ComponentHook>`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **AsAssetId**
  - `fn as_asset_id(self: &Self) -> AssetId<<Self as >::Asset>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`



## bevy_sprite_render::sprite_mesh::sprite_extended_material::SpriteMaterialPlugin

*Struct*

Adds the necessary systems and resources for a [`SpriteMaterial`] of type `M`.

See [`SpriteMaterial`] for more information.

**Generic Parameters:**
- M

**Tuple Struct**: `()`

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_sprite_render::sprite_mesh::sprite_extended_material::SpriteMaterialTemplate

*Struct*

**Generic Parameters:**
- M

**Tuple Struct**: `(<bevy_asset::Handle<M> as bevy_ecs::template::FromTemplate>::Template)`

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Template**
  - `fn build_template(self: &Self, context: & mut bevy_ecs::template::TemplateContext) -> bevy_ecs::error::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`



