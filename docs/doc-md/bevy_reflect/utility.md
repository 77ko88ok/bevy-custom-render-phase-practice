**bevy_reflect > utility**

# Module: utility

## Contents

**Structs**

- [`GenericTypeCell`](#generictypecell) - A container for [`TypedProperty`] over generic types, allowing instances to be stored statically.
- [`NonGenericTypeCell`](#nongenerictypecell) - A container for [`TypeInfo`] over non-generic types, allowing instances to be stored statically.
- [`TypePathComponent`](#typepathcomponent) - Used to store a [`String`] in a [`GenericTypePathCell`] as part of a [`TypePath`] implementation.

**Functions**

- [`reflect_hasher`](#reflect_hasher) - Deterministic fixed state hasher to be used by implementors of [`Reflect::reflect_hash`].

**Traits**

- [`TypedProperty`](#typedproperty) - A type that can be stored in a ([`Non`])[`GenericTypeCell`].

**Type Aliases**

- [`GenericTypeInfoCell`](#generictypeinfocell) - See [`GenericTypeCell`].
- [`GenericTypePathCell`](#generictypepathcell) - See [`GenericTypeCell`].
- [`NonGenericTypeInfoCell`](#nongenerictypeinfocell) - See [`NonGenericTypeCell`].

---

## bevy_reflect::utility::GenericTypeCell

*Struct*

A container for [`TypedProperty`] over generic types, allowing instances to be stored statically.

This is specifically meant for use with generic types. If your type isn't generic,
then use [`NonGenericTypeCell`] instead as it should be much more performant.

`#[derive(TypePath)]` and [`impl_type_path`] should always be used over [`GenericTypePathCell`]
where possible.

## Examples

Implementing [`TypeInfo`] with generics.

```
# use core::any::Any;
# use bevy_reflect::{DynamicTypePath, PartialReflect, Reflect, ReflectMut, ReflectOwned, ReflectRef, tuple_struct::TupleStructInfo, Typed, TypeInfo, TypePath, UnnamedField, ApplyError, Generics, TypeParamInfo};
use bevy_reflect::utility::GenericTypeInfoCell;

struct Foo<T>(T);

impl<T: Reflect + Typed + TypePath> Typed for Foo<T> {
    fn type_info() -> &'static TypeInfo {
        static CELL: GenericTypeInfoCell = GenericTypeInfoCell::new();
        CELL.get_or_insert::<Self, _>(|| {
            let fields = [UnnamedField::new::<T>(0)];
            let info = TupleStructInfo::new::<Self>(&fields)
                .with_generics(Generics::from_iter([TypeParamInfo::new::<T>("T")]));
            TypeInfo::TupleStruct(info)
        })
    }
}
# impl<T: TypePath> TypePath for Foo<T> {
#     fn type_path() -> &'static str { todo!() }
#     fn short_type_path() -> &'static str { todo!() }
# }
# impl<T: PartialReflect + TypePath> PartialReflect for Foo<T> {
#     fn get_represented_type_info(&self) -> Option<&'static TypeInfo> { todo!() }
#     fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect> { todo!() }
#     fn as_partial_reflect(&self) -> &dyn PartialReflect { todo!() }
#     fn as_partial_reflect_mut(&mut self) -> &mut dyn PartialReflect { todo!() }
#     fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>> { todo!() }
#     fn try_as_reflect(&self) -> Option<&dyn Reflect> { todo!() }
#     fn try_as_reflect_mut(&mut self) -> Option<&mut dyn Reflect> { todo!() }
#     fn try_apply(&mut self, value: &dyn PartialReflect) -> Result<(), ApplyError> { todo!() }
#     fn reflect_ref(&self) -> ReflectRef<'_> { todo!() }
#     fn reflect_mut(&mut self) -> ReflectMut<'_> { todo!() }
#     fn reflect_owned(self: Box<Self>) -> ReflectOwned { todo!() }
# }
# impl<T: Reflect + Typed + TypePath> Reflect for Foo<T> {
#     fn into_any(self: Box<Self>) -> Box<dyn Any> { todo!() }
#     fn as_any(&self) -> &dyn Any { todo!() }
#     fn as_any_mut(&mut self) -> &mut dyn Any { todo!() }
#     fn into_reflect(self: Box<Self>) -> Box<dyn Reflect> { todo!() }
#     fn as_reflect(&self) -> &dyn Reflect { todo!() }
#     fn as_reflect_mut(&mut self) -> &mut dyn Reflect { todo!() }
#     fn set(&mut self, value: Box<dyn Reflect>) -> Result<(), Box<dyn Reflect>> { todo!() }
# }
```

 Implementing [`TypePath`] with generics.

```
# use core::any::Any;
# use bevy_reflect::TypePath;
use bevy_reflect::utility::GenericTypePathCell;

struct Foo<T>(T);

impl<T: TypePath> TypePath for Foo<T> {
    fn type_path() -> &'static str {
        static CELL: GenericTypePathCell = GenericTypePathCell::new();
        CELL.get_or_insert::<Self, _>(|| format!("my_crate::foo::Foo<{}>", T::type_path()))
    }

    fn short_type_path() -> &'static str {
        static CELL: GenericTypePathCell = GenericTypePathCell::new();
        CELL.get_or_insert::<Self, _>(|| format!("Foo<{}>", T::short_type_path()))
    }

    fn type_ident() -> Option<&'static str> {
        Some("Foo")
    }

    fn module_path() -> Option<&'static str> {
        Some("my_crate::foo")
    }

    fn crate_name() -> Option<&'static str> {
        Some("my_crate")
    }
}
```
[`impl_type_path`]: crate::impl_type_path
[`TypePath`]: crate::TypePath

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Initialize a [`GenericTypeCell`] for generic types.
- `fn get_or_insert<G, F>(self: &Self, f: F) -> &<T as >::Stored` - Returns a reference to the [`TypedProperty`] stored in the cell.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_reflect::utility::GenericTypeInfoCell

*Type Alias*: `GenericTypeCell<crate::TypeInfo>`

See [`GenericTypeCell`].



## bevy_reflect::utility::GenericTypePathCell

*Type Alias*: `GenericTypeCell<TypePathComponent>`

See [`GenericTypeCell`].



## bevy_reflect::utility::NonGenericTypeCell

*Struct*

A container for [`TypeInfo`] over non-generic types, allowing instances to be stored statically.

This is specifically meant for use with _non_-generic types. If your type _is_ generic,
then use [`GenericTypeCell`] instead. Otherwise, it will not take into account all
monomorphizations of your type.

Non-generic [`TypePath`]s should be trivially generated with string literals and [`concat!`].

## Example

```
# use core::any::Any;
# use bevy_reflect::{DynamicTypePath, NamedField, PartialReflect, Reflect, ReflectMut, ReflectOwned, ReflectRef, structs::StructInfo, Typed, TypeInfo, TypePath, ApplyError};
use bevy_reflect::utility::NonGenericTypeInfoCell;

struct Foo {
    bar: i32
}

impl Typed for Foo {
    fn type_info() -> &'static TypeInfo {
        static CELL: NonGenericTypeInfoCell = NonGenericTypeInfoCell::new();
        CELL.get_or_set(|| {
            let fields = [NamedField::new::<i32>("bar")];
            let info = StructInfo::new::<Self>(&fields);
            TypeInfo::Struct(info)
        })
    }
}
# impl TypePath for Foo {
#     fn type_path() -> &'static str { todo!() }
#     fn short_type_path() -> &'static str { todo!() }
# }
# impl PartialReflect for Foo {
#     fn get_represented_type_info(&self) -> Option<&'static TypeInfo> { todo!() }
#     fn into_partial_reflect(self: Box<Self>) -> Box<dyn PartialReflect> { todo!() }
#     fn as_partial_reflect(&self) -> &dyn PartialReflect { todo!() }
#     fn as_partial_reflect_mut(&mut self) -> &mut dyn PartialReflect { todo!() }
#     fn try_into_reflect(self: Box<Self>) -> Result<Box<dyn Reflect>, Box<dyn PartialReflect>> { todo!() }
#     fn try_as_reflect(&self) -> Option<&dyn Reflect> { todo!() }
#     fn try_as_reflect_mut(&mut self) -> Option<&mut dyn Reflect> { todo!() }
#     fn try_apply(&mut self, value: &dyn PartialReflect) -> Result<(), ApplyError> { todo!() }
#     fn reflect_ref(&self) -> ReflectRef<'_> { todo!() }
#     fn reflect_mut(&mut self) -> ReflectMut<'_> { todo!() }
#     fn reflect_owned(self: Box<Self>) -> ReflectOwned { todo!() }
# }
# impl Reflect for Foo {
#     fn into_any(self: Box<Self>) -> Box<dyn Any> { todo!() }
#     fn as_any(&self) -> &dyn Any { todo!() }
#     fn as_any_mut(&mut self) -> &mut dyn Any { todo!() }
#     fn into_reflect(self: Box<Self>) -> Box<dyn Reflect> { todo!() }
#     fn as_reflect(&self) -> &dyn Reflect { todo!() }
#     fn as_reflect_mut(&mut self) -> &mut dyn Reflect { todo!() }
#     fn set(&mut self, value: Box<dyn Reflect>) -> Result<(), Box<dyn Reflect>> { todo!() }
# }
```

[`TypePath`]: crate::TypePath

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn new() -> Self` - Initialize a [`NonGenericTypeCell`] for non-generic types.
- `fn get_or_set<F>(self: &Self, f: F) -> &<T as >::Stored` - Returns a reference to the [`TypedProperty`] stored in the cell.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`



## bevy_reflect::utility::NonGenericTypeInfoCell

*Type Alias*: `NonGenericTypeCell<crate::TypeInfo>`

See [`NonGenericTypeCell`].



## bevy_reflect::utility::TypePathComponent

*Struct*

Used to store a [`String`] in a [`GenericTypePathCell`] as part of a [`TypePath`] implementation.

[`TypePath`]: crate::TypePath
[`String`]: alloc::string::String

**Unit Struct**

**Traits:** TypedProperty



## bevy_reflect::utility::TypedProperty

*Trait*

A type that can be stored in a ([`Non`])[`GenericTypeCell`].

[`Non`]: NonGenericTypeCell

**Methods:**

- `Stored`: The type of the value stored in [`GenericTypeCell`].



## bevy_reflect::utility::reflect_hasher

*Function*

Deterministic fixed state hasher to be used by implementors of [`Reflect::reflect_hash`].

Hashes should be deterministic across processes so hashes can be used as
checksums for saved scenes, rollback snapshots etc. This function returns
such a hasher.

[`Reflect::reflect_hash`]: crate::Reflect

```rust
fn reflect_hasher() -> bevy_platform::DefaultHasher<'static>
```



