**wgpu_types**

# Module: wgpu_types

## Contents

**Modules**

- [`assertions`](#assertions) - Macros for validation internal to the wgpu.
- [`error`](#error) - Shared types for WebGPU errors. See also:
- [`instance`](#instance) - Types for dealing with Instances.
- [`math`](#math) - Utility math functions.

**Macros**

- [`bytemuck_wrapper`](#bytemuck_wrapper) - Wrapper to unsafely define a wrapper type that can be used with `bytemuck`'s traits.
- [`strict_assert`](#strict_assert) - This is equivalent to [`core::assert`] if the `strict_asserts` feature is activated, otherwise equal to [`core::debug_assert`]
- [`strict_assert_eq`](#strict_assert_eq) - This is equivalent to [`core::assert_eq`] if the `strict_asserts` feature is activated, otherwise equal to [`core::debug_assert_eq`]
- [`strict_assert_ne`](#strict_assert_ne) - This is equivalent to [`core::assert_ne`] if the `strict_asserts` feature is activated, otherwise equal to [`core::debug_assert_ne`]

**Structs**

- [`Color`](#color) - RGBA double precision color.
- [`CommandBufferDescriptor`](#commandbufferdescriptor) - Describes a [`CommandBuffer`](../wgpu/struct.CommandBuffer.html).
- [`CommandEncoderDescriptor`](#commandencoderdescriptor) - Describes a [`CommandEncoder`](../wgpu/struct.CommandEncoder.html).
- [`PipelineStatisticsTypes`](#pipelinestatisticstypes) - Flags for which pipeline data should be recorded in a query.
- [`QuerySetDescriptor`](#querysetdescriptor) - Describes how to create a `QuerySet`.

**Enums**

- [`DeviceLostReason`](#devicelostreason) - Corresponds to a [`GPUDeviceLostReason`].
- [`PollError`](#pollerror) - Error states after a device poll.
- [`PollStatus`](#pollstatus) - Status of device poll operation.
- [`PollType`](#polltype) - Passed to `Device::poll` to control how and if it should block.
- [`QueryType`](#querytype) - Type of queries contained in a [`QuerySet`].

**Constants**

- [`COPY_BUFFER_ALIGNMENT`](#copy_buffer_alignment) - Buffer to buffer copy as well as buffer clear offsets and sizes must be aligned to this number.
- [`COPY_BYTES_PER_ROW_ALIGNMENT`](#copy_bytes_per_row_alignment) - Buffer-texture copies must have [`bytes_per_row`] aligned to this number.
- [`IMMEDIATE_DATA_ALIGNMENT`](#immediate_data_alignment) - Ranges of [writes to immediate data] must be at least this aligned.
- [`MAP_ALIGNMENT`](#map_alignment) - Minimum alignment of buffer mappings.
- [`MAXIMUM_SUBGROUP_MAX_SIZE`](#maximum_subgroup_max_size) - The maximum allowed value for [`AdapterInfo::subgroup_max_size`].
- [`MINIMUM_SUBGROUP_MIN_SIZE`](#minimum_subgroup_min_size) - The minimum allowed value for [`AdapterInfo::subgroup_min_size`].
- [`QUERY_RESOLVE_BUFFER_ALIGNMENT`](#query_resolve_buffer_alignment) - An [offset into the query resolve buffer] has to be aligned to this.
- [`QUERY_SET_MAX_QUERIES`](#query_set_max_queries) - Maximum number of query result slots that can be requested in a [`QuerySetDescriptor`].
- [`QUERY_SIZE`](#query_size) - Size in bytes of a single piece of [query] data.
- [`VERTEX_ALIGNMENT`](#vertex_alignment) - [Vertex buffer offsets] and [strides] have to be a multiple of this number.
- [`VERTEX_STRIDE_ALIGNMENT`](#vertex_stride_alignment) - [Vertex buffer strides] have to be a multiple of this number.

**Type Aliases**

- [`BufferAddress`](#bufferaddress) - Integral type used for [`Buffer`] offsets and sizes.
- [`BufferSize`](#buffersize) - Integral type used for [`BufferSlice`] sizes.
- [`DynamicOffset`](#dynamicoffset) - Integral type used for
- [`ShaderLocation`](#shaderlocation) - Integral type used for binding locations in shaders.

---

## wgpu_types::BufferAddress

*Type Alias*: `u64`

Integral type used for [`Buffer`] offsets and sizes.

[`Buffer`]: ../wgpu/struct.Buffer.html



## wgpu_types::BufferSize

*Type Alias*: `core::num::NonZeroU64`

Integral type used for [`BufferSlice`] sizes.

Note that while this type is non-zero, a [`Buffer`] *per se* can have a size of zero,
but no slice or mapping can be created from it.

[`Buffer`]: ../wgpu/struct.Buffer.html
[`BufferSlice`]: ../wgpu/struct.BufferSlice.html



## wgpu_types::COPY_BUFFER_ALIGNMENT

*Constant*: `BufferAddress`

Buffer to buffer copy as well as buffer clear offsets and sizes must be aligned to this number.



## wgpu_types::COPY_BYTES_PER_ROW_ALIGNMENT

*Constant*: `u32`

Buffer-texture copies must have [`bytes_per_row`] aligned to this number.

This doesn't apply to [`Queue::write_texture`][Qwt], only to [`copy_buffer_to_texture()`]
and [`copy_texture_to_buffer()`].

[`bytes_per_row`]: TexelCopyBufferLayout::bytes_per_row
[`copy_buffer_to_texture()`]: ../wgpu/struct.Queue.html#method.copy_buffer_to_texture
[`copy_texture_to_buffer()`]: ../wgpu/struct.Queue.html#method.copy_texture_to_buffer
[Qwt]: ../wgpu/struct.Queue.html#method.write_texture



## wgpu_types::Color

*Struct*

RGBA double precision color.

This is not to be used as a generic color type, only for specific wgpu interfaces.

**Fields:**
- `r: f64` - Red component of the color
- `g: f64` - Green component of the color
- `b: f64` - Blue component of the color
- `a: f64` - Alpha component of the color

**Methods:**


**Traits:** Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`



## wgpu_types::CommandBufferDescriptor

*Struct*

Describes a [`CommandBuffer`](../wgpu/struct.CommandBuffer.html).

Corresponds to [WebGPU `GPUCommandBufferDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucommandbufferdescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label of this command buffer.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> CommandBufferDescriptor<K>` - Takes a closure and maps the label of the command buffer descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::CommandEncoderDescriptor

*Struct*

Describes a [`CommandEncoder`](../wgpu/struct.CommandEncoder.html).

Corresponds to [WebGPU `GPUCommandEncoderDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpucommandencoderdescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label for the command encoder. This will show up in graphics debuggers for easy identification.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> CommandEncoderDescriptor<K>` - Takes a closure and maps the label of the command encoder descriptor into another.

**Traits:** Eq

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::DeviceLostReason

*Enum*

Corresponds to a [`GPUDeviceLostReason`].

[`GPUDeviceLostReason`]: https://www.w3.org/TR/webgpu/#enumdef-gpudevicelostreason

**Variants:**
- `Unknown` - The device was lost for an unspecific reason, including driver errors.
- `Destroyed` - The device's `destroy` method was called.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::DynamicOffset

*Type Alias*: `u32`

Integral type used for
[dynamic bind group offsets](../wgpu/struct.RenderPass.html#method.set_bind_group).



## wgpu_types::IMMEDIATE_DATA_ALIGNMENT

*Constant*: `u32`

Ranges of [writes to immediate data] must be at least this aligned.

[writes to immediate data]: ../wgpu/struct.RenderPass.html#method.set_immediates



## wgpu_types::MAP_ALIGNMENT

*Constant*: `BufferAddress`

Minimum alignment of buffer mappings.

The range passed to [`map_async()`] or [`get_mapped_range()`] must be at least this aligned.

[`map_async()`]: ../wgpu/struct.Buffer.html#method.map_async
[`get_mapped_range()`]: ../wgpu/struct.Buffer.html#method.get_mapped_range



## wgpu_types::MAXIMUM_SUBGROUP_MAX_SIZE

*Constant*: `u32`

The maximum allowed value for [`AdapterInfo::subgroup_max_size`].

See <https://gpuweb.github.io/gpuweb/#gpuadapterinfo>
where you can always use these values on all devices.



## wgpu_types::MINIMUM_SUBGROUP_MIN_SIZE

*Constant*: `u32`

The minimum allowed value for [`AdapterInfo::subgroup_min_size`].

See <https://gpuweb.github.io/gpuweb/#gpuadapterinfo>
where you can always use these values on all devices



## wgpu_types::PipelineStatisticsTypes

*Struct*

Flags for which pipeline data should be recorded in a query.

Used in [`QueryType`].

The amount of values written when resolved depends
on the amount of flags set. For example, if 3 flags are set, 3
64-bit values will be written per query.

The order they are written is the order they are declared
in these bitflags. For example, if you enabled `CLIPPER_PRIMITIVES_OUT`
and `COMPUTE_SHADER_INVOCATIONS`, it would write 16 bytes,
the first 8 bytes being the primitive out value, the last 8
bytes being the compute shader invocation count.

**Tuple Struct**: `()`

**Methods:**

- `fn empty() -> Self` - Get a flags value with all bits unset.
- `fn all() -> Self` - Get a flags value with all known bits set.
- `fn bits(self: &Self) -> u8` - Get the underlying bits value.
- `fn from_bits(bits: u8) -> $crate::__private::core::option::Option<Self>` - Convert from a bits value.
- `fn from_bits_truncate(bits: u8) -> Self` - Convert from a bits value, unsetting any unknown bits.
- `fn from_bits_retain(bits: u8) -> Self` - Convert from a bits value exactly.
- `fn from_name(name: &str) -> $crate::__private::core::option::Option<Self>` - Get a flags value with the bits of a flag with the given name set.
- `fn is_empty(self: &Self) -> bool` - Whether all bits in `self` are unset.
- `fn is_all(self: &Self) -> bool` - Whether all known bits in this flags value are set.
- `fn intersects(self: &Self, other: Self) -> bool` - Whether any set bits in `other` are also set in `self`.
- `fn contains(self: &Self, other: Self) -> bool` - Whether all set bits in `other` are also set in `self`.
- `fn insert(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn remove(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- `fn toggle(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn set(self: & mut Self, other: Self, value: bool)` - Call `insert` when `value` is `true` or `remove` when `value` is `false`.
- `fn intersection(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- `fn union(self: Self, other: Self) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- `fn difference(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- `fn symmetric_difference(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- `fn complement(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- `fn iter(self: &Self) -> $crate::iter::Iter<PipelineStatisticsTypes>` - Yield a set of contained flags values.
- `fn iter_names(self: &Self) -> $crate::iter::IterNames<PipelineStatisticsTypes>` - Yield a set of contained named flags values.

**Traits:** Copy, Eq, PublicFlags

**Trait Implementations:**

- **BitAnd**
  - `fn bitand(self: Self, other: Self) -> Self` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Extend**
  - `fn extend<T>(self: & mut Self, iterator: T)` - The bitwise or (`|`) of the bits in each flags value.
- **IntoIterator**
  - `fn into_iter(self: Self) -> <Self as >::IntoIter`
- **Octal**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOrAssign**
  - `fn bitor_assign(self: & mut Self, other: Self)` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitXor**
  - `fn bitxor(self: Self, other: Self) -> Self` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **SubAssign**
  - `fn sub_assign(self: & mut Self, other: Self)` - The intersection of `self` with the complement of `other` (`&!`).
- **Not**
  - `fn not(self: Self) -> Self` - The bitwise negation (`!`) of the bits in `self`, truncating the result.
- **Flags**
  - `fn bits(self: &Self) -> u8`
  - `fn from_bits_retain(bits: u8) -> PipelineStatisticsTypes`
  - `fn all_named() -> PipelineStatisticsTypes`
- **Binary**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **UpperHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **BitOr**
  - `fn bitor(self: Self, other: PipelineStatisticsTypes) -> Self` - The bitwise or (`|`) of the bits in `self` and `other`.
- **BitAndAssign**
  - `fn bitand_assign(self: & mut Self, other: Self)` - The bitwise and (`&`) of the bits in `self` and `other`.
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Sub**
  - `fn sub(self: Self, other: Self) -> Self` - The intersection of `self` with the complement of `other` (`&!`).
- **FromIterator**
  - `fn from_iter<T>(iterator: T) -> Self` - The bitwise or (`|`) of the bits in each flags value.
- **LowerHex**
  - `fn fmt(self: &Self, f: & mut $crate::__private::core::fmt::Formatter) -> $crate::__private::core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **BitXorAssign**
  - `fn bitxor_assign(self: & mut Self, other: Self)` - The bitwise exclusive-or (`^`) of the bits in `self` and `other`.
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::PollError

*Enum*

Error states after a device poll.

**Variants:**
- `Timeout` - The requested Wait timed out before the submission was completed.
- `WrongSubmissionIndex(u64, u64)` - The requested Wait was given a wrong submission index.

**Traits:** Error

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## wgpu_types::PollStatus

*Enum*

Status of device poll operation.

**Variants:**
- `QueueEmpty` - There are no active submissions in flight as of the beginning of the poll call.
- `WaitSucceeded` - The requested Wait was satisfied before the timeout.
- `Poll` - This was a poll.

**Methods:**

- `fn is_queue_empty(self: &Self) -> bool` - Returns true if the result is [`Self::QueueEmpty`].
- `fn wait_finished(self: &Self) -> bool` - Returns true if the result is either [`Self::WaitSucceeded`] or [`Self::QueueEmpty`].

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## wgpu_types::PollType

*Enum*

Passed to `Device::poll` to control how and if it should block.

**Generic Parameters:**
- T

**Variants:**
- `Wait{ submission_index: Option<T>, timeout: Option<core::time::Duration> }` - On wgpu-core based backends, block until the given submission has
- `Poll` - Check the device for a single time without blocking.

**Methods:**

- `fn wait_indefinitely() -> Self` - Wait indefinitely until for the most recent submission to complete.
- `fn is_wait(self: &Self) -> bool` - This `PollType` represents a wait of some kind.
- `fn map_index<U, F>(self: Self, func: F) -> PollType<U>` - Map on the wait index type.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::QUERY_RESOLVE_BUFFER_ALIGNMENT

*Constant*: `BufferAddress`

An [offset into the query resolve buffer] has to be aligned to this.

[offset into the query resolve buffer]: ../wgpu/struct.CommandEncoder.html#method.resolve_query_set



## wgpu_types::QUERY_SET_MAX_QUERIES

*Constant*: `u32`

Maximum number of query result slots that can be requested in a [`QuerySetDescriptor`].



## wgpu_types::QUERY_SIZE

*Constant*: `u32`

Size in bytes of a single piece of [query] data.

[query]: ../wgpu/struct.QuerySet.html



## wgpu_types::QuerySetDescriptor

*Struct*

Describes how to create a `QuerySet`.

Corresponds to [WebGPU `GPUQuerySetDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpuquerysetdescriptor).

**Generic Parameters:**
- L

**Fields:**
- `label: L` - Debug label for the query set.
- `ty: QueryType` - Kind of query that this query set should contain.
- `count: u32` - Total number of query result slots the set contains. Must not be zero.

**Methods:**

- `fn map_label<'a, K, impl FnOnce(&'a L) -> K>(self: &'a Self, fun: impl Trait) -> QuerySetDescriptor<K>` - Takes a closure and maps the label of the query set descriptor into another.

**Trait Implementations:**

- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::QueryType

*Enum*

Type of queries contained in a [`QuerySet`].

Each query set may contain any number of queries, but they must all be of the same type.

Corresponds to [WebGPU `GPUQueryType`](
https://gpuweb.github.io/gpuweb/#enumdef-gpuquerytype).

[`QuerySet`]: ../wgpu/struct.QuerySet.html

**Variants:**
- `Occlusion` - An occlusion query reports whether any of the fragments drawn within the scope of the query
- `Timestamp` - A timestamp query records a GPU-timestamp value
- `PipelineStatistics(PipelineStatisticsTypes)` - A pipeline statistics query records information about the execution of pipelines;

**Traits:** Copy

**Trait Implementations:**

- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## wgpu_types::ShaderLocation

*Type Alias*: `u32`

Integral type used for binding locations in shaders.

Used in [`VertexAttribute`]s and errors.

[`VertexAttribute`]: ../wgpu/struct.VertexAttribute.html



## wgpu_types::VERTEX_ALIGNMENT

*Constant*: `BufferAddress`

[Vertex buffer offsets] and [strides] have to be a multiple of this number.

[Vertex buffer offsets]: ../wgpu/util/trait.RenderEncoder.html#tymethod.set_vertex_buffer
[strides]: ../wgpu/struct.VertexBufferLayout.html#structfield.array_stride



## wgpu_types::VERTEX_STRIDE_ALIGNMENT

*Constant*: `BufferAddress`

[Vertex buffer strides] have to be a multiple of this number.

[Vertex buffer strides]: ../wgpu/struct.VertexBufferLayout.html#structfield.array_stride



## Module: assertions

Macros for validation internal to the wgpu.

This module defines assertion macros that respect `wgpu-type`'s
`"strict_asserts"` feature.

Because `wgpu-core`'s public APIs validate their arguments in all
types of builds, for performance, the `track` module skips some of
Rust's usual run-time checks on its internal operations in release
builds. However, some `wgpu-core` applications have a strong
preference for robustness over performance. To accommodate them,
`wgpu-core`'s `"strict_asserts"` feature enables that validation
in both debug and release builds.



## wgpu_types::bytemuck_wrapper

*Declarative Macro*

Wrapper to unsafely define a wrapper type that can be used with `bytemuck`'s traits.

This is very useful as it allows us to use bytemuck on foreign types. Despite the
unsafe assertion, it means that bytemuck is handling all the actual casting,
so we can't screw up size or alignment handling.

Once wrapped you can use the [`bytemuck::TransparentWrapper`] methods and
all the free methods that come with [`bytemuck::Pod`] and [`bytemuck::Zeroable`].

# Safety

Once wrapped, the resulting type must follow all the invariants
of the [`bytemuck::Pod`] and [`bytemuck::Zeroable`] traits.

```rust
macro_rules! bytemuck_wrapper {
    (unsafe struct $name:ident($inner:ty)) => { ... };
}
```



## Module: error

Shared types for WebGPU errors. See also:
<https://gpuweb.github.io/gpuweb/#errors-and-debugging>



## Module: instance

Types for dealing with Instances.



## Module: math

Utility math functions.



## wgpu_types::strict_assert

*Declarative Macro*

This is equivalent to [`core::assert`] if the `strict_asserts` feature is activated, otherwise equal to [`core::debug_assert`]

```rust
macro_rules! strict_assert {
    ( $( $arg:tt )* ) => { ... };
}
```



## wgpu_types::strict_assert_eq

*Declarative Macro*

This is equivalent to [`core::assert_eq`] if the `strict_asserts` feature is activated, otherwise equal to [`core::debug_assert_eq`]

```rust
macro_rules! strict_assert_eq {
    ( $( $arg:tt )* ) => { ... };
}
```



## wgpu_types::strict_assert_ne

*Declarative Macro*

This is equivalent to [`core::assert_ne`] if the `strict_asserts` feature is activated, otherwise equal to [`core::debug_assert_ne`]

```rust
macro_rules! strict_assert_ne {
    ( $( $arg:tt )* ) => { ... };
}
```



