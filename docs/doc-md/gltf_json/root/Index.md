**gltf_json > root > Index**

# Module: root::Index

## Contents

**Functions**

- [`push`](#push) - Given a vector of glTF objects, call [`Vec::push()`] to insert it into the vector,

---

## gltf_json::root::Index::push

*Function*

Given a vector of glTF objects, call [`Vec::push()`] to insert it into the vector,
then return an [`Index`] for it.

This allows you to easily obtain [`Index`] values with the correct index and type when
creating a glTF asset. Note that for [`Root`], you can call [`Root::push()`] without
needing to retrieve the correct vector first.

# Panics

Panics if the vector has [`u32::MAX`] or more elements, in which case an `Index` cannot be
created.

```rust
fn push(vec: & mut Vec<T>, value: T) -> Index<T>
```



