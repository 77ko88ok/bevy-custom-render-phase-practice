**wgsl_types > inst > Instance**

# Module: inst::Instance

## Contents

**Functions**

- [`storable_zero_value`](#storable_zero_value) - For types that are not *constructible*, but are *storable*, there is no zero-value,
- [`view`](#view) - Get an instance representing a memory view.
- [`zero_value`](#zero_value) - Zero-value initialize an instance of a given type.

---

## wgsl_types::inst::Instance::storable_zero_value

*Function*

For types that are not *constructible*, but are *storable*, there is no zero-value,
but it is possible to initialize a variable storing an instance of the type.

In practice, these types are only atomics and composite of atomics (array and struct)
in the `workgroup` address space.

There are other non-constructible, storable types, but they live in host-managed
address spaces:

* textures and samplers in the `handle` address space.
* runtime-sized arrays in the `storage` address space.

```rust
fn storable_zero_value(ty: &Type) -> Result<Self, crate::Error>
```



## wgsl_types::inst::Instance::view

*Function*

Get an instance representing a memory view.

There are two ways to create a memory view:
* Accessing a `struct` component (`struct.member`)
* Indexing an `array`, `vec`, or `mat` (`arr[n]`)

Reference: <https://www.w3.org/TR/WGSL/#memory-views>

```rust
fn view(self: &Self, view: &MemView) -> Result<&Instance, crate::Error>
```



## wgsl_types::inst::Instance::zero_value

*Function*

Zero-value initialize an instance of a given type.

```rust
fn zero_value(ty: &Type) -> Result<Self, crate::Error>
```



