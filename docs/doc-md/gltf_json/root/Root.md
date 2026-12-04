**gltf_json > root > Root**

# Module: root::Root

## Contents

**Functions**

- [`get`](#get) - Returns a single item from the root object.
- [`push`](#push) - Insert the given value into this (as via [`Vec::push()`]), then return the [`Index`] to it.

---

## gltf_json::root::Root::get

*Function*

Returns a single item from the root object.

```rust
fn get<T>(self: &Self, index: Index<T>) -> Option<&T>
```



## gltf_json::root::Root::push

*Function*

Insert the given value into this (as via [`Vec::push()`]), then return the [`Index`] to it.

This allows you to easily obtain [`Index`] values with the correct index and type when
creating a glTF asset.

If you have a mutable borrow conflict when using this method, consider using the more
explicit [`Index::push()`] method, passing it only the necessary vector.

# Panics

Panics if there are already [`u32::MAX`] or more elements of this type,
in which case an `Index` cannot be created.

```rust
fn push<T>(self: & mut Self, value: T) -> Index<T>
```



