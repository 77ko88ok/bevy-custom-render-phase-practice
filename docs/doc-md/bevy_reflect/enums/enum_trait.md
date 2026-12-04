**bevy_reflect > enums > enum_trait**

# Module: enums::enum_trait

## Contents

**Structs**

- [`EnumInfo`](#enuminfo) - A container for compile-time enum info, used by [`TypeInfo`](crate::TypeInfo).
- [`VariantFieldIter`](#variantfielditer) - An iterator over the fields in the current enum variant.

**Enums**

- [`VariantField`](#variantfield) - A field in the current enum variant.

**Traits**

- [`Enum`](#enum) - A trait used to power [enum-like] operations via [reflection].

---

## bevy_reflect::enums::enum_trait::Enum

*Trait*

A trait used to power [enum-like] operations via [reflection].

This allows enums to be processed and modified dynamically at runtime without
necessarily knowing the actual type.
Enums are much more complex than their struct counterparts.
As a result, users will need to be mindful of conventions, considerations,
and complications when working with this trait.

# Variants

An enum is a set of choices called _variants_.
An instance of an enum can only exist as one of these choices at any given time.
Consider Rust's [`Option<T>`]. It's an enum with two variants: [`None`] and [`Some`].
If you're `None`, you can't be `Some` and vice versa.

> ⚠️ __This is very important:__
> The [`Enum`] trait represents an enum _as one of its variants_.
> It does not represent the entire enum since that's not true to how enums work.

Variants come in a few [flavors](VariantType):

| Variant Type | Syntax                         |
| ------------ | ------------------------------ |
| Unit         | `MyEnum::Foo`                  |
| Tuple        | `MyEnum::Foo( i32, i32 )`      |
| Struct       | `MyEnum::Foo{ value: String }` |

As you can see, a unit variant contains no fields, while tuple and struct variants
can contain one or more fields.
The fields in a tuple variant is defined by their _order_ within the variant.
Index `0` represents the first field in the variant and so on.
Fields in struct variants (excluding tuple structs), on the other hand, are
represented by a _name_.

# Implementation

> 💡 This trait can be automatically implemented using [`#[derive(Reflect)]`](derive@crate::Reflect)
> on an enum definition.

Despite the fact that enums can represent multiple states, traits only exist in one state
and must be applied to the entire enum rather than a particular variant.
Because of this limitation, the [`Enum`] trait must not only _represent_ any of the
three variant types, but also define the _methods_ for all three as well.

What does this mean? It means that even though a unit variant contains no fields, a
representation of that variant using the [`Enum`] trait will still contain methods for
accessing fields!
Again, this is to account for _all three_ variant types.

We recommend using the built-in [`#[derive(Reflect)]`](derive@crate::Reflect) macro to automatically handle all the
implementation details for you.
However, if you _must_ implement this trait manually, there are a few things to keep in mind...

## Field Order

While tuple variants identify their fields by the order in which they are defined, struct
variants identify fields by their name.
However, both should allow access to fields by their defined order.

The reason all fields, regardless of variant type, need to be accessible by their order is
due to field iteration.
We need a way to iterate through each field in a variant, and the easiest way of achieving
that is through the use of field order.

The derive macro adds proper struct variant handling for [`Enum::index_of`], [`Enum::name_at`]
and [`Enum::field_at[_mut]`](Enum::field_at) methods.
The first two methods are __required__ for all struct variant types.
By convention, implementors should also handle the last method as well, but this is not
a strict requirement.

## Field Names

Implementors may choose to handle [`Enum::index_of`], [`Enum::name_at`], and
[`Enum::field[_mut]`](Enum::field) for tuple variants by considering stringified `usize`s to be
valid names (such as `"3"`).
This isn't wrong to do, but the convention set by the derive macro is that it isn't supported.
It's preferred that these strings be converted to their proper `usize` representations and
the [`Enum::field_at[_mut]`](Enum::field_at) methods be used instead.

[enum-like]: https://doc.rust-lang.org/book/ch06-01-defining-an-enum.html
[reflection]: crate
[`None`]: Option<T>::None
[`Some`]: Option<T>::Some
[`Reflect`]: bevy_reflect_derive::Reflect

**Methods:**

- `field`: Returns a reference to the value of the field (in the current variant) with the given name.
- `field_at`: Returns a reference to the value of the field (in the current variant) at the given index.
- `field_mut`: Returns a mutable reference to the value of the field (in the current variant) with the given name.
- `field_at_mut`: Returns a mutable reference to the value of the field (in the current variant) at the given index.
- `index_of`: Returns the index of the field (in the current variant) with the given name.
- `name_at`: Returns the name of the field (in the current variant) with the given index.
- `iter_fields`: Returns an iterator over the values of the current variant's fields.
- `field_len`: Returns the number of fields in the current variant.
- `variant_name`: The name of the current variant.
- `variant_index`: The index of the current variant.
- `variant_type`: The type of the current variant.
- `to_dynamic_enum`: Creates a new [`DynamicEnum`] from this enum.
- `is_variant`: Returns true if the current variant's type matches the given one.
- `variant_path`: Returns the full path to the current variant.
- `get_represented_enum_info`: Will return `None` if [`TypeInfo`] is not available.



## bevy_reflect::enums::enum_trait::EnumInfo

*Struct*

A container for compile-time enum info, used by [`TypeInfo`](crate::TypeInfo).

**Methods:**

- `fn new<TEnum>(variants: &[VariantInfo]) -> Self` - Create a new [`EnumInfo`].
- `fn with_custom_attributes(self: Self, custom_attributes: CustomAttributes) -> Self` - Sets the custom attributes for this enum.
- `fn variant_names(self: &Self) -> &[&'static str]` - A slice containing the names of all variants in order.
- `fn variant(self: &Self, name: &str) -> Option<&VariantInfo>` - Get a variant with the given name.
- `fn variant_at(self: &Self, index: usize) -> Option<&VariantInfo>` - Get a variant at the given index.
- `fn index_of(self: &Self, name: &str) -> Option<usize>` - Get the index of the variant with the given name.
- `fn variant_path(self: &Self, name: &str) -> String` - Returns the full path to the given variant.
- `fn contains_variant(self: &Self, name: &str) -> bool` - Checks if a variant with the given name exists within this enum.
- `fn iter(self: &Self) -> Iter<VariantInfo>` - Iterate over the variants of this enum.
- `fn variant_len(self: &Self) -> usize` - The number of variants in this enum.
- `fn ty(self: &Self) -> &$crate::ty::Type` - The underlying Rust [type].
- `fn type_id(self: &Self) -> ::core::any::TypeId` - The [`TypeId`] of this type.
- `fn type_path(self: &Self) -> &'static str` - The [stable, full type path] of this type.
- `fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable` - A representation of the type path of this type.
- `fn is<T>(self: &Self) -> bool` - Check if the given type matches this one.
- `fn custom_attributes(self: &Self) -> &$crate::attributes::CustomAttributes` - Returns the custom attributes for this item.
- `fn get_attribute<T>(self: &Self) -> Option<&T>` - Gets a custom attribute by type.
- `fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>` - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- `fn has_attribute<T>(self: &Self) -> bool` - Returns `true` if this item has a custom attribute of the specified type.
- `fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool` - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).
- `fn generics(self: &Self) -> &crate::generics::Generics` - Gets the generic parameters for this type.
- `fn with_generics(self: Self, generics: crate::generics::Generics) -> Self` - Sets the generic parameters for this type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_reflect::enums::enum_trait::VariantField

*Enum*

A field in the current enum variant.

**Generic Parameters:**
- 'a

**Variants:**
- `Struct(&'a str, &'a dyn PartialReflect)` - The name and value of a field in a struct variant.
- `Tuple(&'a dyn PartialReflect)` - The value of a field in a tuple variant.

**Methods:**

- `fn name(self: &Self) -> Option<&'a str>` - Returns the name of a struct variant field, or [`None`] for a tuple variant field.
- `fn value(self: &Self) -> &'a dyn PartialReflect` - Gets a reference to the value of this field.



## bevy_reflect::enums::enum_trait::VariantFieldIter

*Struct*

An iterator over the fields in the current enum variant.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(container: &'a dyn Enum) -> Self` - Creates a new [`VariantFieldIter`].

**Traits:** ExactSizeIterator

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
  - `fn size_hint(self: &Self) -> (usize, Option<usize>)`



