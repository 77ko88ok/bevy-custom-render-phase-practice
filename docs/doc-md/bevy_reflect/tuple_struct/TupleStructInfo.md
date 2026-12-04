**bevy_reflect > tuple_struct > TupleStructInfo**

# Module: tuple_struct::TupleStructInfo

## Contents

**Functions**

- [`get_attribute`](#get_attribute) - Gets a custom attribute by type.
- [`get_attribute_by_id`](#get_attribute_by_id) - Gets a custom attribute by its [`TypeId`](core::any::TypeId).
- [`has_attribute`](#has_attribute) - Returns `true` if this item has a custom attribute of the specified type.
- [`has_attribute_by_id`](#has_attribute_by_id) - Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).
- [`type_path_table`](#type_path_table) - A representation of the type path of this type.

---

## bevy_reflect::tuple_struct::TupleStructInfo::get_attribute

*Function*

Gets a custom attribute by type.

For dynamically accessing an attribute, see [`get_attribute_by_id`](Self::get_attribute_by_id).

```rust
fn get_attribute<T>(self: &Self) -> Option<&T>
```



## bevy_reflect::tuple_struct::TupleStructInfo::get_attribute_by_id

*Function*

Gets a custom attribute by its [`TypeId`](core::any::TypeId).

This is the dynamic equivalent of [`get_attribute`](Self::get_attribute).

```rust
fn get_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> Option<&dyn $crate::Reflect>
```



## bevy_reflect::tuple_struct::TupleStructInfo::has_attribute

*Function*

Returns `true` if this item has a custom attribute of the specified type.

For dynamically checking if an attribute exists, see [`has_attribute_by_id`](Self::has_attribute_by_id).

```rust
fn has_attribute<T>(self: &Self) -> bool
```



## bevy_reflect::tuple_struct::TupleStructInfo::has_attribute_by_id

*Function*

Returns `true` if this item has a custom attribute with the specified [`TypeId`](::core::any::TypeId).

This is the dynamic equivalent of [`has_attribute`](Self::has_attribute)

```rust
fn has_attribute_by_id(self: &Self, id: ::core::any::TypeId) -> bool
```



## bevy_reflect::tuple_struct::TupleStructInfo::type_path_table

*Function*

A representation of the type path of this type.

Provides dynamic access to all methods on [`TypePath`].

[`TypePath`]: crate::type_path::TypePath

```rust
fn type_path_table(self: &Self) -> &$crate::type_path::TypePathTable
```



