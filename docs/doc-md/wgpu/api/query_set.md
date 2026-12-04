**wgpu > api > query_set**

# Module: api::query_set

## Contents

**Structs**

- [`QuerySet`](#queryset) - Handle to a query set.

**Type Aliases**

- [`QuerySetDescriptor`](#querysetdescriptor) - Describes a [`QuerySet`].

---

## wgpu::api::query_set::QuerySet

*Struct*

Handle to a query set.

A `QuerySet` is an opaque, mutable storage location for the results of queries:
which are small pieces of information extracted from other operations such as render passes.
See [`QueryType`] for what types of information can be collected.

Each query writes data into one or more result slots in the `QuerySet`, which must be created
with a sufficient number of slots for that usage. Each result slot is a an unsigned 64-bit
number.

Using queries consists of the following steps:

1. Create a `QuerySet` of the appropriate type and number of query result slots
   using [`Device::create_query_set()`].
2. Pass the `QuerySet` to the commands which will write to it.
   See [`QueryType`] for the possible commands.
3. Execute the command [`CommandEncoder::resolve_query_set()`].
   This converts the opaque data stored in a `QuerySet` into [`u64`]s stored in a [`Buffer`].
4. Make use of that buffer, such as by copying its contents to the CPU
   or reading it from a compute shader.

Corresponds to [WebGPU `GPUQuerySet`](https://gpuweb.github.io/gpuweb/#queryset).

**Methods:**

- `fn destroy(self: &Self)` - Destroys the [`QuerySet`], releasing its resources.
- `fn ty(self: &Self) -> QueryType` - Returns the type of queries stored.
- `fn count(self: &Self) -> u32` - Returns the number of query result slots.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`



## wgpu::api::query_set::QuerySetDescriptor

*Type Alias*: `wgt::QuerySetDescriptor<Label<'a>>`

Describes a [`QuerySet`].

For use with [`Device::create_query_set`].

Corresponds to [WebGPU `GPUQuerySetDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuquerysetdescriptor).



