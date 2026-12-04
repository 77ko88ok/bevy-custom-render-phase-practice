**bevy_camera > visibility > render_layers**

# Module: visibility::render_layers

## Contents

**Structs**

- [`RenderLayers`](#renderlayers) - Defines which rendering layers an entity belongs to.

**Constants**

- [`DEFAULT_LAYERS`](#default_layers)

**Type Aliases**

- [`Layer`](#layer) - An identifier for a rendering layer.

---

## bevy_camera::visibility::render_layers::DEFAULT_LAYERS

*Constant*: `&RenderLayers`



## bevy_camera::visibility::render_layers::Layer

*Type Alias*: `usize`

An identifier for a rendering layer.



## bevy_camera::visibility::render_layers::RenderLayers

*Struct*

Defines which rendering layers an entity belongs to.

A camera renders an entity only when their render layers intersect.

The [`Default`] instance of `RenderLayers` contains layer `0`, the first layer. Entities
without this component also belong to layer `0`.

An empty `RenderLayers` makes the entity invisible.

**Tuple Struct**: `()`

**Methods:**

- `fn layer(n: Layer) -> Self` - Create a new `RenderLayers` belonging to the given layer.
- `fn none() -> Self` - Create a new `RenderLayers` that belongs to no layers.
- `fn from_layers(layers: &[Layer]) -> Self` - Create a `RenderLayers` from a list of layers.
- `fn with(self: Self, layer: Layer) -> Self` - Add the given layer.
- `fn without(self: Self, layer: Layer) -> Self` - Removes the given rendering layer.
- `fn iter(self: &Self) -> impl Trait` - Get an iterator of the layers.
- `fn intersects(self: &Self, other: &RenderLayers) -> bool` - Determine if a `RenderLayers` intersects another.
- `fn bits(self: &Self) -> &[u64]` - Get the bitmask representation of the contained layers.
- `fn intersection(self: &Self, other: &Self) -> Self` - Returns the set of [layers](Layer) shared by two instances of [`RenderLayers`].
- `fn union(self: &Self, other: &Self) -> Self` - Returns all [layers](Layer) included in either instance of [`RenderLayers`].
- `fn symmetric_difference(self: &Self, other: &Self) -> Self` - Returns all [layers](Layer) included in exactly one of the instances of [`RenderLayers`].

**Traits:** Eq

**Trait Implementations:**

- **FromIterator**
  - `fn from_iter<T>(i: T) -> Self`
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
  - `fn debug(self: &Self, f: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **BitAnd**
  - `fn bitand(self: Self, rhs: Self) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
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
- **Default**
  - `fn default() -> Self` - By default, this structure includes layer `0`, which represents the first layer.
- **TupleStruct**
  - `fn field(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::tuple_struct::TupleStructFieldIter`
  - `fn to_dynamic_tuple_struct(self: &Self) -> ::core::result::Result<bevy_reflect::tuple_struct::DynamicTupleStruct, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **BitXor**
  - `fn bitxor(self: Self, rhs: Self) -> <Self as >::Output`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **BitOr**
  - `fn bitor(self: Self, rhs: Self) -> <Self as >::Output`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



