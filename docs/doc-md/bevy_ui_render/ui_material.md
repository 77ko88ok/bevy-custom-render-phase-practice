**bevy_ui_render > ui_material**

# Module: ui_material

## Contents

**Structs**

- [`MaterialNode`](#materialnode)
- [`MaterialNodeTemplate`](#materialnodetemplate)
- [`UiMaterialKey`](#uimaterialkey)

**Traits**

- [`UiMaterial`](#uimaterial) - Materials are used alongside [`UiMaterialPlugin`](crate::UiMaterialPlugin) and [`MaterialNode`]

---

## bevy_ui_render::ui_material::MaterialNode

*Struct*

**Generic Parameters:**
- M

**Tuple Struct**: `(bevy_asset::Handle<M>)`

**Traits:** Eq, FromTemplate, SyncComponent

**Trait Implementations:**

- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **ExtractComponent**
  - `fn extract_component(item: bevy_ecs::query::QueryItem<<Self as >::QueryData>) -> ::core::option::Option<<Self as >::Out>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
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
- **From**
  - `fn from(value: Handle<M>) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## bevy_ui_render::ui_material::MaterialNodeTemplate

*Struct*

**Generic Parameters:**
- M

**Tuple Struct**: `(<bevy_asset::Handle<M> as bevy_ecs::template::FromTemplate>::Template)`

**Trait Implementations:**

- **Template**
  - `fn build_template(self: &Self, context: & mut bevy_ecs::template::TemplateContext) -> bevy_ecs::error::Result<<Self as >::Output>`
  - `fn clone_template(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_ui_render::ui_material::UiMaterial

*Trait*

Materials are used alongside [`UiMaterialPlugin`](crate::UiMaterialPlugin) and [`MaterialNode`]
to spawn entities that are rendered with a specific [`UiMaterial`] type. They serve as an easy to use high level
way to render `Node` entities with custom shader logic.

`UiMaterials` must implement [`AsBindGroup`] to define how data will be transferred to the GPU and bound in shaders.
[`AsBindGroup`] can be derived, which makes generating bindings straightforward. See the [`AsBindGroup`] docs for details.

Materials must also implement [`Asset`] so they can be treated as such.

If you are only using the fragment shader, make sure your shader imports the `UiVertexOutput`
from `bevy_ui_render::ui_vertex_output` and uses it as the input of your fragment shader like the
example below does.

# Example

Here is a simple [`UiMaterial`] implementation. The [`AsBindGroup`] derive has many features. To see what else is available,
check out the [`AsBindGroup`] documentation.
```
# use bevy_ui::prelude::*;
# use bevy_ecs::prelude::*;
# use bevy_image::Image;
# use bevy_reflect::TypePath;
# use bevy_render::render_resource::AsBindGroup;
# use bevy_color::LinearRgba;
# use bevy_shader::ShaderRef;
# use bevy_asset::{Handle, AssetServer, Assets, Asset};
# use bevy_ui_render::prelude::*;

#[derive(AsBindGroup, Asset, TypePath, Debug, Clone)]
pub struct CustomMaterial {
    // Uniform bindings must implement `ShaderType`, which will be used to convert the value to
    // its shader-compatible equivalent. Most core math types already implement `ShaderType`.
    #[uniform(0)]
    color: LinearRgba,
    // Images can be bound as textures in shaders. If the Image's sampler is also needed, just
    // add the sampler attribute with a different binding index.
    #[texture(1)]
    #[sampler(2)]
    color_texture: Handle<Image>,
}

// All functions on `UiMaterial` have default impls. You only need to implement the
// functions that are relevant for your material.
impl UiMaterial for CustomMaterial {
    fn fragment_shader() -> ShaderRef {
        "shaders/custom_material.wesl".into()
    }
}

// Spawn an entity using `CustomMaterial`.
fn setup(mut commands: Commands, mut materials: ResMut<Assets<CustomMaterial>>, asset_server: Res<AssetServer>) {
    commands.spawn((
        MaterialNode(materials.add(CustomMaterial {
            color: LinearRgba::RED,
            color_texture: asset_server.load("some_image.png"),
        })),
        Node {
            width: Val::Percent(100.0),
            ..Default::default()
        },
    ));
}
```
In WESL shaders, the material's binding would look like this:

If you only use the fragment shader make sure to import `UiVertexOutput` from
`bevy_ui_render::ui_vertex_output` in your wesl shader.
Also note that bind group 0 is always bound to the [`View Uniform`](bevy_render::view::ViewUniform)
and the [`Globals Uniform`](bevy_render::globals::GlobalsUniform).

```wesl
import bevy_ui_render::ui_vertex_output::UiVertexOutput;

struct CustomMaterial {
    color: vec4<f32>,
}

@group(1) @binding(0)
var<uniform> material: CustomMaterial;
@group(1) @binding(1)
var color_texture: texture_2d<f32>;
@group(1) @binding(2)
var color_sampler: sampler;

@fragment
fn fragment(in: UiVertexOutput) -> @location(0) vec4<f32> {

}
```

**Methods:**

- `vertex_shader`: Returns this materials vertex shader. If [`ShaderRef::Default`] is returned, the default UI
- `fragment_shader`: Returns this materials fragment shader. If [`ShaderRef::Default`] is returned, the default
- `stack_z_offset`
- `specialize`



## bevy_ui_render::ui_material::UiMaterialKey

*Struct*

**Generic Parameters:**
- M

**Fields:**
- `target_format: bevy_render::TextureFormat`
- `bind_group_data: <M as >::Data`

**Traits:** Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



