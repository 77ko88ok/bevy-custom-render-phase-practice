**bevy_ui > measurement**

# Module: measurement

## Contents

**Structs**

- [`ContentSize`](#contentsize) - A node with a `ContentSize` component is a node where its size
- [`FixedMeasure`](#fixedmeasure) - A `FixedMeasure` is a `Measure` that ignores all constraints and
- [`MeasureArgs`](#measureargs) - Inputs provided to [`Measure::measure`].
- [`ResolvedAxis`](#resolvedaxis) - Resolved values for per-axis size constraints.

**Enums**

- [`NodeMeasure`](#nodemeasure) - A type to serve as Taffy's node context (which allows the content size of leaf nodes to be computed)

**Traits**

- [`Measure`](#measure) - A `Measure` is used to compute the size of a UI node

---

## bevy_ui::measurement::ContentSize

*Struct*

A node with a `ContentSize` component is a node where its size
is based on its content.

**Methods:**

- `fn set(self: & mut Self, measure: NodeMeasure)` - Set a `Measure` for the UI node entity with this component
- `fn clear(self: & mut Self)` - Clear the current `Measure` for this UI node.
- `fn fixed_size(size: Vec2) -> ContentSize` - Creates a `ContentSize` with a `Measure` that always returns given `size` argument, regardless of the UI layout's constraints.

**Trait Implementations:**

- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut Formatter) -> core::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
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



## bevy_ui::measurement::FixedMeasure

*Struct*

A `FixedMeasure` is a `Measure` that ignores all constraints and
always returns the same size.

**Fields:**
- `size: bevy_math::Vec2`

**Trait Implementations:**

- **Measure**
  - `fn measure(self: & mut Self, _: MeasureArgs) -> Vec2`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`



## bevy_ui::measurement::Measure

*Trait*

A `Measure` is used to compute the size of a UI node
when the size of that node is based on its content.

**Methods:**

- `measure`: Calculate the size of the node given the constraints.



## bevy_ui::measurement::MeasureArgs

*Struct*

Inputs provided to [`Measure::measure`].

**Generic Parameters:**
- 'a

**Fields:**
- `known_width: Option<f32>` - The known width from Taffy if this size is definite.
- `known_height: Option<f32>` - The known height from Taffy if this size is definite.
- `available_width: AvailableSpace` - The horizontal space available for this UI node.
- `available_height: AvailableSpace` - The vertical space available for this UI node.
- `font_system: &'a  mut bevy_text::FontCx` - Parley font database, needed for text measurement.
- `buffer: Option<&'a  mut bevy_text::ComputedTextBlock>` - Text layout buffer used to compute intrinsic text size when required.
- `style: &'a taffy::Style` - Resolved style for this node in physical pixels.

**Methods:**

- `fn resolve_width(self: &Self) -> ResolvedAxis` - Resolve the node's width constraints and the effective width.
- `fn resolve_height(self: &Self) -> ResolvedAxis` - Resolve the node's height constraints and the effective height.



## bevy_ui::measurement::NodeMeasure

*Enum*

A type to serve as Taffy's node context (which allows the content size of leaf nodes to be computed)

It has specific variants for common built-in types to avoid making them opaque and needing to box them
by wrapping them in a closure and a Custom variant that allows arbitrary measurement closures if required.

**Variants:**
- `Fixed(FixedMeasure)`
- `Text(crate::widget::TextMeasure)`
- `Image(crate::widget::ImageMeasure)`
- `Custom(Box<dyn Measure>)`

**Trait Implementations:**

- **Measure**
  - `fn measure(self: & mut Self, measure_args: MeasureArgs) -> Vec2`



## bevy_ui::measurement::ResolvedAxis

*Struct*

Resolved values for per-axis size constraints.

**Fields:**
- `min: Option<f32>` - Resolved minimum size along this axis.
- `preferred: Option<f32>` - Resolved preferred size along this axis.
- `max: Option<f32>` - Resolved maximum size along this axis.
- `effective: Option<f32>` - Effective size along this axis after applying known size and min/max clamping.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



