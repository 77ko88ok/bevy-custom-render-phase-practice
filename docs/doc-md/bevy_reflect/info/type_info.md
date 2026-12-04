**bevy_reflect > info > type_info**

# Module: info::type_info

## Contents

**Enums**

- [`TypeInfo`](#typeinfo) - Compile-time type information for various reflected types.

---

## bevy_reflect::info::type_info::TypeInfo

*Enum*

Compile-time type information for various reflected types.

Generally, for any given type, this value can be retrieved in one of four ways:

1. [`Typed::type_info`]
2. [`DynamicTyped::reflect_type_info`]
3. [`PartialReflect::get_represented_type_info`]
4. [`TypeRegistry::get_type_info`]

Each returns a static reference to [`TypeInfo`], but they all have their own use cases.
For example, if you know the type at compile time, [`Typed::type_info`] is probably
the simplest. If you have a `dyn Reflect` you can use [`DynamicTyped::reflect_type_info`].
If all you have is a `dyn PartialReflect`, you'll probably want [`PartialReflect::get_represented_type_info`].
Lastly, if all you have is a [`TypeId`] or [type path], you will need to go through
[`TypeRegistry::get_type_info`].

You may also opt to use [`TypeRegistry::get_type_info`] in place of the other methods simply because
it can be more performant. This is because those other methods may require attaining a lock on
the static [`TypeInfo`], while the registry simply checks a map.

[`Typed::type_info`]: crate::info::Typed::type_info
[`DynamicTyped::reflect_type_info`]: crate::info::DynamicTyped::reflect_type_info
[`TypeRegistry::get_type_info`]: crate::TypeRegistry::get_type_info
[`PartialReflect::get_represented_type_info`]: crate::PartialReflect::get_represented_type_info
[type path]: crate::type_path::TypePath::type_path

**Variants:**
- `Struct(crate::structs::StructInfo)` - Type information for a [struct-like] type.
- `TupleStruct(crate::tuple_struct::TupleStructInfo)` - Type information for a [tuple-struct-like] type.
- `Tuple(crate::tuple::TupleInfo)` - Type information for a [tuple-like] type.
- `List(crate::list::ListInfo)` - Type information for a [list-like] type.
- `Array(crate::array::ArrayInfo)` - Type information for an [array-like] type.
- `Map(crate::map::MapInfo)` - Type information for a [map-like] type.
- `Set(crate::set::SetInfo)` - Type information for a [set-like] type.
- `Enum(crate::enums::EnumInfo)` - Type information for an [enum-like] type.
- `Opaque(crate::OpaqueInfo)` - Type information for an opaque type - see the [`OpaqueInfo`] docs for

**Methods:**

- `fn as_struct(self: &Self) -> Result<&StructInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`StructInfo`].
- `fn as_tuple_struct(self: &Self) -> Result<&TupleStructInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`TupleStructInfo`].
- `fn as_tuple(self: &Self) -> Result<&TupleInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`TupleInfo`].
- `fn as_list(self: &Self) -> Result<&ListInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`ListInfo`].
- `fn as_array(self: &Self) -> Result<&ArrayInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`ArrayInfo`].
- `fn as_map(self: &Self) -> Result<&MapInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`MapInfo`].
- `fn as_set(self: &Self) -> Result<&SetInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`SetInfo`].
- `fn as_enum(self: &Self) -> Result<&EnumInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`EnumInfo`].
- `fn as_opaque(self: &Self) -> Result<&OpaqueInfo, $crate::info::error::TypeInfoError>` - Attempts a cast to [`OpaqueInfo`].
- `fn ty(self: &Self) -> &Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> TypeId` - The [`TypeId`] of the underlying type.
- `fn type_path_table(self: &Self) -> &TypePathTable` - A representation of the type path of the underlying type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of the underlying type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn kind(self: &Self) -> ReflectKind` - Returns the [kind] of this `TypeInfo`.
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.

**Traits:** TypedProperty

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



