**bevy_sprite_render > tilemap_chunk > tile_orientation**

# Module: tilemap_chunk::tile_orientation

## Contents

**Enums**

- [`TileOrientation`](#tileorientation) - The set of possible tile orientations.

---

## bevy_sprite_render::tilemap_chunk::tile_orientation::TileOrientation

*Enum*

The set of possible tile orientations.
These represent all possible results of mirroring the tile horizontally
and/or vertically, and/or rotation by 90 degree increments.

Rotation is measured counter-clockwise as elsewhere in Bevy.

The representation is a `u8` value where the bits (from most significant to least
significant), represent:

- Bit 2: Mirroring the tile horizontally (left and right sides are swapped)
- Bit 1: Mirroring the tile vertically (top and bottom are swapped)
- Bit 0: Mirroring the tile diagonally (top-right and bottom-left corners are swapped)

The order in which the mirroring is performed matters - the tile is first mirrored
horizontally (if specified), then vertically, then finally diagonally, in the UV
coordinate system.

Note that different coordinate systems are used for UV mapping and Bevy world
coordinates (e.g. in UV maps, the y component increases towards the bottom of
the tile, in Bevy it increases towards the top). This means that the ordering
in which the mirroring is applied differs in different coordinate systems.

The ordering of the enum starts from the default orientation (no rotation or mirroring),
then we have successive 90 degree counter-clockwise rotations. Then we have a tile
mirrored horizontally, and then the results of successive 90 degree counter-clockwise
rotations of the mirrored tile.

The enum values can be easily converted to the format used for tile indices in [Tiled](https://www.mapeditor.org/) maps,
where bits 31, 30 and 29 correspond to bits 2, 1 and 0 of this enum's values.
So for a given enum value, we can just use `value << 29` to produce the bits required
in a Tiled index.

**Variants:**
- `Default`
- `Rotate90`
- `Rotate180`
- `Rotate270`
- `MirrorH`
- `MirrorHRotate90`
- `MirrorHRotate180`
- `MirrorHRotate270`

**Methods:**

- `fn from_bools(mirror_h: bool, mirror_v: bool, mirror_d: bool) -> TileOrientation` - Create a [`TileOrientation`] based on whether each mirror is applied
- `fn mirror_h(self: &Self) -> bool` - True if the tile is mirrored horizontally
- `fn mirror_v(self: &Self) -> bool` - True if the tile is mirrored vertically
- `fn mirror_d(self: &Self) -> bool` - True if the tile is mirrored diagonally
- `fn inverse(self: &Self) -> TileOrientation` - This method treats each [`TileOrientation`] as the transform from
- `fn apply_to_ivec2(self: &Self, pos: &IVec2) -> IVec2` - This method treats the [`TileOrientation`] as the transform from
- `fn and_then(self: &Self, then: TileOrientation) -> TileOrientation` - This method treats each [`TileOrientation`] as the transform from

**Traits:** Copy, Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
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
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`



