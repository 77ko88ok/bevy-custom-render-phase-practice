**bevy_render > render_resource > atomic_pod**

# Module: render_resource::atomic_pod

## Contents

**Structs**

- [`AtomicPodU32Blob`](#atomicpodu32blob)
- [`AtomicPodUnitBlob`](#atomicpodunitblob)

**Traits**

- [`AtomicPod`](#atomicpod) - Data that can be converted to an array of [`std::sync::atomic::AtomicU32`]
- [`AtomicPodBlob`](#atomicpodblob) - Describes a type that has the same bit pattern as another type, but is made

---

## bevy_render::render_resource::atomic_pod::AtomicPod

*Trait*

Data that can be converted to an array of [`std::sync::atomic::AtomicU32`]
values.

That array is known as the *blob* ([`Self::Blob`]). The trait provides
methods to copy data into and out of the blob type.

Note that, while implementing this trait isn't unsafe, it can be tedious,
and in any case implementing [`AtomicPodBlob`] *is* unsafe. Therefore, you
should almost always use the `impl_atomic_pod!` macro to produce
implementations of this trait.

**Methods:**

- `Blob`: The *blob* type that allows shared mutation.
- `read_from_blob`: Produces a value of this type from the blob, typically by reading its
- `write_to_blob`: Copies the `self` value to the blob, typically by writing its fields one



## bevy_render::render_resource::atomic_pod::AtomicPodBlob

*Trait*

Describes a type that has the same bit pattern as another type, but is made
up entirely of an array of [`std::sync::atomic::AtomicU32`] values.

This trait enables values of whatever type this mirrors to be written from
multiple threads. It's memory-safe because the type must be POD. However,
this doesn't protect against data races; it's possible for safe code to see
partially-updated values, which might be incorrect. Therefore, use this type
with caution.

The [`crate::impl_atomic_pod`] macro that generates an implementation of
[`AtomicPod`] automatically generates a blob type that implements
[`AtomicPodBlob`]. This is the preferred way to implement this trait and
doesn't require any unsafe code.

# Safety

This trait must only be implemented by types that are `#[repr(transparent)]`
wrappers around `[AtomicU32; N]` for some N (where N may legally be 0).
That's because values implementing this trait are read as a `&[u8]` when
uploading to the GPU.



## bevy_render::render_resource::atomic_pod::AtomicPodU32Blob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 1])`

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(pod: &'a u32) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



## bevy_render::render_resource::atomic_pod::AtomicPodUnitBlob

*Struct*

**Tuple Struct**: `([::core::sync::atomic::AtomicU32; 0])`

**Traits:** AtomicPodBlob

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **From**
  - `fn from(pod: &'a ()) -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Default**
  - `fn default() -> Self`



