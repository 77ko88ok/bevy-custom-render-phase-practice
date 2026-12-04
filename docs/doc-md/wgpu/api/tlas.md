**wgpu > api > tlas**

# Module: api::tlas

## Contents

**Structs**

- [`Tlas`](#tlas) - Top Level Acceleration Structure (TLAS).

**Type Aliases**

- [`CreateTlasDescriptor`](#createtlasdescriptor) - Descriptor to create top level acceleration structures.

---

## wgpu::api::tlas::CreateTlasDescriptor

*Type Alias*: `wgt::CreateTlasDescriptor<crate::Label<'a>>`

Descriptor to create top level acceleration structures.



## wgpu::api::tlas::Tlas

*Struct*

Top Level Acceleration Structure (TLAS).

A TLAS contains a series of [TLAS instances], which are a reference to
a BLAS and a transformation matrix placing the geometry in the world.

A TLAS also contains an extra set of TLAS instances in a device readable form, you cant interact
directly with these, instead you have to build the TLAS with [TLAS instances].

[TLAS instances]: TlasInstance

**Methods:**

- `fn as_hal<A>(self: & mut Self) -> Option<impl Trait>` - Get the [`wgpu_hal`] acceleration structure from this `Tlas`.
- `fn get(self: &Self) -> &[Option<TlasInstance>]` - Get a reference to all instances.
- `fn get_mut_slice(self: & mut Self, range: Range<usize>) -> Option<& mut [Option<TlasInstance>]>` - Get a mutable slice to a range of instances.
- `fn get_mut_single(self: & mut Self, index: usize) -> Option<& mut Option<TlasInstance>>` - Get a single mutable reference to an instance.
- `fn as_binding(self: &Self) -> BindingResource` - Get the binding resource for the underling acceleration structure, to be used when creating a [`BindGroup`]

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: usize) -> & mut <Self as >::Output`
- **IndexMut**
  - `fn index_mut(self: & mut Self, index: Range<usize>) -> & mut <Self as >::Output`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Index**
  - `fn index(self: &Self, index: usize) -> &<Self as >::Output`
- **Index**
  - `fn index(self: &Self, index: Range<usize>) -> &<Self as >::Output`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`



