**bevy_gizmos > gizmos**

# Module: gizmos

## Contents

**Structs**

- [`GizmoBuffer`](#gizmobuffer) - Buffer for gizmo vertex data.
- [`GizmoBufferView`](#gizmobufferview) - Read-only view into [`GizmoBuffer`] data.
- [`GizmoStorage`](#gizmostorage) - Storage of gizmo primitives.
- [`Gizmos`](#gizmos) - A [`SystemParam`] for drawing gizmos.
- [`Swap`](#swap) - Swap buffer for a specific clearing context.

---

## bevy_gizmos::gizmos::GizmoBuffer

*Struct*

Buffer for gizmo vertex data.

**Generic Parameters:**
- Config
- Clear

**Fields:**
- `list_positions: Vec<bevy_math::Vec3>` - The positions of line segment endpoints.
- `list_colors: Vec<bevy_color::LinearRgba>` - The colors of line segment endpoints.
- `strip_positions: Vec<bevy_math::Vec3>` - The positions of line strip vertices.
- `strip_colors: Vec<bevy_color::LinearRgba>` - The colors of line strip vertices.

**Methods:**

- `fn rounded_rect<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec2, color: impl Trait) -> RoundedRectBuilder<Config, Clear>` - Draw a wireframe rectangle with rounded corners in 3D.
- `fn rounded_rect_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec2, color: impl Trait) -> RoundedRectBuilder<Config, Clear>` - Draw a wireframe rectangle with rounded corners in 2D.
- `fn rounded_cuboid<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec3, color: impl Trait) -> RoundedCuboidBuilder<Config, Clear>` - Draw a wireframe cuboid with rounded corners in 3D.
- `fn arc_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, angle: f32, radius: f32, isometry: impl Trait, color: impl Trait) -> Arc3dBuilder<Config, Clear>` - Draw an arc, which is a part of the circumference of a circle, in 3D. For default values
- `fn short_arc_3d_between<impl Into<Color>>(self: & mut Self, center: Vec3, from: Vec3, to: Vec3, color: impl Trait) -> Arc3dBuilder<Config, Clear>` - Draws the shortest arc between two points (`from` and `to`) relative to a specified `center` point.
- `fn long_arc_3d_between<impl Into<Color>>(self: & mut Self, center: Vec3, from: Vec3, to: Vec3, color: impl Trait) -> Arc3dBuilder<Config, Clear>` - Draws the longest arc between two points (`from` and `to`) relative to a specified `center` point.
- `fn short_arc_2d_between<impl Into<Color>>(self: & mut Self, center: Vec2, from: Vec2, to: Vec2, color: impl Trait) -> Arc2dBuilder<Config, Clear>` - Draws the shortest arc between two points (`from` and `to`) relative to a specified `center` point.
- `fn long_arc_2d_between<impl Into<Color>>(self: & mut Self, center: Vec2, from: Vec2, to: Vec2, color: impl Trait) -> Arc2dBuilder<Config, Clear>` - Draws the longest arc between two points (`from` and `to`) relative to a specified `center` point.
- `fn ellipse<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: Vec2, color: impl Trait) -> EllipseBuilder<Config, Clear>` - Draw an ellipse in 3D with the given `isometry` applied.
- `fn ellipse_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: Vec2, color: impl Trait) -> Ellipse2dBuilder<Config, Clear>` - Draw an ellipse in 2D with the given `isometry` applied.
- `fn circle<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, radius: f32, color: impl Trait) -> EllipseBuilder<Config, Clear>` - Draw a circle in 3D with the given `isometry` applied.
- `fn circle_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, radius: f32, color: impl Trait) -> Ellipse2dBuilder<Config, Clear>` - Draw a circle in 2D with the given `isometry` applied.
- `fn sphere<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, radius: f32, color: impl Trait) -> SphereBuilder<Config, Clear>` - Draw a wireframe sphere in 3D made out of 3 circles around the axes with the given
- `fn curve_2d<impl Curve<Vec2>, impl IntoIterator<Item = f32>, impl Into<Color>>(self: & mut Self, curve_2d: impl Trait, times: impl Trait, color: impl Trait)` - Draw a curve, at the given time points, sampling in 2D.
- `fn curve_3d<impl Curve<Vec3>, impl IntoIterator<Item = f32>, impl Into<Color>>(self: & mut Self, curve_3d: impl Trait, times: impl Trait, color: impl Trait)` - Draw a curve, at the given time points, sampling in 3D.
- `fn curve_gradient_2d<C, impl Curve<Vec2>, impl IntoIterator<Item = (f32, C)>>(self: & mut Self, curve_2d: impl Trait, times_with_colors: impl Trait)` - Draw a curve, at the given time points, sampling in 2D, with a color gradient.
- `fn curve_gradient_3d<C, impl Curve<Vec3>, impl IntoIterator<Item = (f32, C)>>(self: & mut Self, curve_3d: impl Trait, times_with_colors: impl Trait)` - Draw a curve, at the given time points, sampling in 3D, with a color gradient.
- `fn clear(self: & mut Self)` - Clear all data.
- `fn buffer(self: &Self) -> GizmoBufferView` - Read-only view into the buffers data.
- `fn line<impl Into<Color>>(self: & mut Self, start: Vec3, end: Vec3, color: impl Trait)` - Draw a line in 3D from `start` to `end`.
- `fn line_gradient<C>(self: & mut Self, start: Vec3, end: Vec3, start_color: C, end_color: C)` - Draw a line in 3D with a color gradient from `start` to `end`.
- `fn ray<impl Into<Color>>(self: & mut Self, start: Vec3, vector: Vec3, color: impl Trait)` - Draw a line in 3D from `start` to `start + vector`.
- `fn ray_gradient<C>(self: & mut Self, start: Vec3, vector: Vec3, start_color: C, end_color: C)` - Draw a line in 3D with a color gradient from `start` to `start + vector`.
- `fn linestrip<impl IntoIterator<Item = Vec3>, impl Into<Color>>(self: & mut Self, positions: impl Trait, color: impl Trait)` - Draw a line in 3D made of straight segments between the points.
- `fn lineloop<impl IntoIterator<Item = Vec3>, impl Into<Color>>(self: & mut Self, positions: impl Trait, color: impl Trait)` - Draw a line in 3D made of straight segments between the points, with the first and last connected.
- `fn linestrip_gradient<C, impl IntoIterator<Item = (Vec3, C)>>(self: & mut Self, points: impl Trait)` - Draw a line in 3D made of straight segments between the points, with a color gradient.
- `fn rect<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec2, color: impl Trait)` - Draw a wireframe rectangle in 3D with the given `isometry` applied.
- `fn cube<impl TransformPoint, impl Into<Color>>(self: & mut Self, transform: impl Trait, color: impl Trait)` - Draw a wireframe cube in 3D.
- `fn aabb_3d<impl Into<Aabb3d>, impl TransformPoint, impl Into<Color>>(self: & mut Self, aabb: impl Trait, transform: impl Trait, color: impl Trait)` - Draw a wireframe aabb in 3D.
- `fn line_2d<impl Into<Color>>(self: & mut Self, start: Vec2, end: Vec2, color: impl Trait)` - Draw a line in 2D from `start` to `end`.
- `fn line_gradient_2d<C>(self: & mut Self, start: Vec2, end: Vec2, start_color: C, end_color: C)` - Draw a line in 2D with a color gradient from `start` to `end`.
- `fn linestrip_2d<impl IntoIterator<Item = Vec2>, impl Into<Color>>(self: & mut Self, positions: impl Trait, color: impl Trait)` - Draw a line in 2D made of straight segments between the points.
- `fn lineloop_2d<impl IntoIterator<Item = Vec2>, impl Into<Color>>(self: & mut Self, positions: impl Trait, color: impl Trait)` - Draw a line in 2D made of straight segments between the points, with the first and last connected.
- `fn linestrip_gradient_2d<C, impl IntoIterator<Item = (Vec2, C)>>(self: & mut Self, positions: impl Trait)` - Draw a line in 2D made of straight segments between the points, with a color gradient.
- `fn ray_2d<impl Into<Color>>(self: & mut Self, start: Vec2, vector: Vec2, color: impl Trait)` - Draw a line in 2D from `start` to `start + vector`.
- `fn ray_gradient_2d<C>(self: & mut Self, start: Vec2, vector: Vec2, start_color: C, end_color: C)` - Draw a line in 2D with a color gradient from `start` to `start + vector`.
- `fn rect_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, size: Vec2, color: impl Trait)` - Draw a wireframe rectangle in 2D with the given `isometry` applied.
- `fn text<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, text: &str, font_size: f32, anchor: Vec2, color: impl Trait)` - Draw text using a stroke font with the given isometry applied.
- `fn text_sections<impl Into<Isometry3d>>(self: & mut Self, isometry: impl Trait, sections: &[(&str, Color)], font_size: f32, anchor: Vec2)` - Draw text using a stroke font with the given isometry applied, coloring each section
- `fn text_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, text: &str, font_size: f32, anchor: Vec2, color: impl Trait)` - Draw text using a stroke font in 2d with the given isometry applied.
- `fn text_sections_2d<impl Into<Isometry2d>>(self: & mut Self, isometry: impl Trait, sections: &[(&str, Color)], font_size: f32, anchor: Vec2)` - Draw text using a stroke font in 2d with the given isometry applied, coloring each section
- `fn axes<impl TransformPoint>(self: & mut Self, transform: impl Trait, base_length: f32)` - Draw a set of axes local to the given transform (`transform`), with length scaled by a factor
- `fn axes_2d<impl TransformPoint>(self: & mut Self, transform: impl Trait, base_length: f32)` - Draw a set of axes local to the given transform (`transform`), with length scaled by a factor
- `fn arc_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, arc_angle: f32, radius: f32, color: impl Trait) -> Arc2dBuilder<Config, Clear>` - Draw an arc, which is a part of the circumference of a circle, in 2D.
- `fn new() -> Self` - Constructs an empty `GizmoBuffer`.
- `fn arrow<impl Into<Color>>(self: & mut Self, start: Vec3, end: Vec3, color: impl Trait) -> ArrowBuilder<Config, Clear>` - Draw an arrow in 3D, from `start` to `end`. Has four tips for convenient viewing from any direction.
- `fn arrow_2d<impl Into<Color>>(self: & mut Self, start: Vec2, end: Vec2, color: impl Trait) -> ArrowBuilder<Config, Clear>` - Draw an arrow in 2D (on the xy plane), from `start` to `end`.
- `fn cross<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: f32, color: impl Trait)` - Draw a cross in 3D with the given `isometry` applied.
- `fn cross_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, half_size: f32, color: impl Trait)` - Draw a cross in 2D with the given `isometry` applied.
- `fn grid<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, cell_count: UVec2, spacing: Vec2, color: impl Trait) -> GridBuilder2d<Config, Clear>` - Draw a 2D grid in 3D.
- `fn grid_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, cell_count: UVec3, spacing: Vec3, color: impl Trait) -> GridBuilder3d<Config, Clear>` - Draw a 3D grid of voxel-like cells.
- `fn grid_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, isometry: impl Trait, cell_count: UVec2, spacing: Vec2, color: impl Trait) -> GridBuilder2d<Config, Clear>` - Draw a grid in 2D.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Capsule2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Cylinder, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Triangle2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<'a, impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Ellipse, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Polyline3d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Arc2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Plane2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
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
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Rhombus, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &ConicalFrustum, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **SystemBuffer**
  - `fn queue(self: & mut Self, _system_meta: &SystemMeta, world: DeferredWorld)`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &RegularPolygon, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Polyline2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &CircularSegment, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Segment3d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Dir2, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Line2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Capsule3d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Tetrahedron, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Sphere, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Annulus, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Polygon, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Cuboid, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Segment2d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &CircularSector, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Line3d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Torus, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Dir3, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Rectangle, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Triangle3d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Cone, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive2d**
  - `fn primitive_2d<impl Into<Isometry2d>, impl Into<Color>>(self: & mut Self, primitive: &Circle, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **GizmoPrimitive3d**
  - `fn primitive_3d<impl Into<Isometry3d>, impl Into<Color>>(self: & mut Self, primitive: &Plane3d, isometry: impl Trait, color: impl Trait) -> <Self as >::Output`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Default**
  - `fn default() -> Self`



## bevy_gizmos::gizmos::GizmoBufferView

*Struct*

Read-only view into [`GizmoBuffer`] data.

**Generic Parameters:**
- 'a

**Fields:**
- `list_positions: &'a Vec<bevy_math::Vec3>` - Vertex positions for line-list topology.
- `list_colors: &'a Vec<bevy_color::LinearRgba>` - Vertex colors for line-list topology.
- `strip_positions: &'a Vec<bevy_math::Vec3>` - Vertex positions for line-strip topology.
- `strip_colors: &'a Vec<bevy_color::LinearRgba>` - Vertex colors for line-strip topology.



## bevy_gizmos::gizmos::GizmoStorage

*Struct*

Storage of gizmo primitives.

**Generic Parameters:**
- Config
- Clear

**Methods:**

- `fn append_storage<OtherConfig, OtherClear>(self: & mut Self, other: &GizmoStorage<OtherConfig, OtherClear>)` - Combine the other gizmo storage with this one.
- `fn clear(self: & mut Self)` - Clear this gizmo storage of any requested gizmos.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_gizmos::gizmos::Gizmos

*Struct*

A [`SystemParam`] for drawing gizmos.

They are drawn in immediate mode, which means they will be rendered only for
the frames, or ticks when in [`FixedMain`](bevy_app::FixedMain), in which
they are spawned.

A system in [`Main`](bevy_app::Main) will be cleared each rendering
frame, while a system in [`FixedMain`](bevy_app::FixedMain) will be
cleared each time the [`RunFixedMainLoop`](bevy_app::RunFixedMainLoop)
schedule is run.

Gizmos should be spawned before the [`Last`](bevy_app::Last) schedule
to ensure they are drawn.

To set up your own clearing context (useful for custom scheduling similar
to [`FixedMain`](bevy_app::FixedMain)):

```
use bevy_gizmos::{prelude::*, *, gizmos::GizmoStorage};
# use bevy_app::prelude::*;
# use bevy_ecs::{schedule::ScheduleLabel, prelude::*};
# #[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
# struct StartOfMyContext;
# #[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
# struct EndOfMyContext;
# #[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
# struct StartOfRun;
# #[derive(ScheduleLabel, Clone, Debug, PartialEq, Eq, Hash)]
# struct EndOfRun;
# struct MyContext;
struct ClearContextSetup;
impl Plugin for ClearContextSetup {
    fn build(&self, app: &mut App) {
        app.init_resource::<GizmoStorage<DefaultGizmoConfigGroup, MyContext>>()
           // Make sure this context starts/ends cleanly if inside another context. E.g. it
           // should start after the parent context starts and end after the parent context ends.
           .add_systems(StartOfMyContext, start_gizmo_context::<DefaultGizmoConfigGroup, MyContext>)
           // If not running multiple times, put this with [`start_gizmo_context`].
           .add_systems(StartOfRun, clear_gizmo_context::<DefaultGizmoConfigGroup, MyContext>)
           // If not running multiple times, put this with [`end_gizmo_context`].
           .add_systems(EndOfRun, collect_requested_gizmos::<DefaultGizmoConfigGroup, MyContext>)
           .add_systems(EndOfMyContext, end_gizmo_context::<DefaultGizmoConfigGroup, MyContext>)
           .add_systems(
               Last,
               propagate_gizmos::<DefaultGizmoConfigGroup, MyContext>.before(GizmoMeshSystems),
           );
    }
}
```

**Generic Parameters:**
- 'w
- 's
- Config
- Clear

**Fields:**
- `config: &'w crate::GizmoConfig` - The currently used [`GizmoConfig`]
- `config_ext: &'w Config` - The currently used [`GizmoConfigGroup`]

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut SystemMeta, system_access: & mut SystemAccess, world: & mut World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &SystemMeta, world: & mut World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &SystemMeta, world: DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &SystemMeta, world: UnsafeWorldCell<'w>, change_tick: Tick) -> Result<<Self as >::Item, SystemParamValidationError>`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



## bevy_gizmos::gizmos::Swap

*Struct*

Swap buffer for a specific clearing context.

This is to stash/store the default/requested gizmos so another context can
be substituted for that duration.

**Generic Parameters:**
- Clear

**Tuple Struct**: `()`



