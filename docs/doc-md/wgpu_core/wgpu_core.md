**wgpu_core**

# Module: wgpu_core

## Contents

**Modules**

- [`binding_model`](#binding_model)
- [`command`](#command) - # Command Encoding
- [`device`](#device)
- [`error`](#error)
- [`global`](#global)
- [`hub`](#hub) -  Allocating resource ids, and tracking the resources they refer to.
- [`id`](#id)
- [`identity`](#identity)
- [`instance`](#instance)
- [`limits`](#limits) - Functionality related to device and adapter limits.
- [`pipeline`](#pipeline)
- [`present`](#present) -  Presentation.
- [`ray_tracing`](#ray_tracing)
- [`registry`](#registry)
- [`resource`](#resource)
- [`storage`](#storage)
- [`validation`](#validation)

**Macros**

- [`impl_labeled`](#impl_labeled)
- [`impl_parent_device`](#impl_parent_device)
- [`impl_resource_type`](#impl_resource_type)
- [`impl_storage_item`](#impl_storage_item)
- [`impl_trackable`](#impl_trackable)

**Functions**

- [`hal_label`](#hal_label)

**Type Aliases**

- [`Label`](#label)
- [`RawString`](#rawstring)
- [`SubmissionIndex`](#submissionindex) - The index of a queue submission.

---

## wgpu_core::Label

*Type Alias*: `Option<alloc::Cow<'a, str>>`



## wgpu_core::RawString

*Type Alias*: `*const core::ffi::c_char`



## wgpu_core::SubmissionIndex

*Type Alias*: `hal::FenceValue`

The index of a queue submission.

These are the values stored in `Device::fence`.



## Module: binding_model



## Module: command

# Command Encoding

TODO: High-level description of command encoding.

The convention in this module is that functions accepting a [`&mut dyn
hal::DynCommandEncoder`] are low-level helpers and may assume the encoder is
in the open state, ready to encode commands. Encoders that are not open
should be nested within some other container that provides additional
state tracking, like [`InnerCommandEncoder`].



## Module: device



## Module: error



## Module: global



## wgpu_core::hal_label

*Function*

```rust
fn hal_label<T>(opt: Option<T>, flags: wgt::InstanceFlags) -> Option<T>
```



## Module: hub

 Allocating resource ids, and tracking the resources they refer to.

The `wgpu_core` API uses identifiers of type [`Id<R>`] to refer to
resources of type `R`. For example, [`id::DeviceId`] is an alias for
`Id<markers::Device>`, and [`id::BufferId`] is an alias for
`Id<markers::Buffer>`. `Id` implements `Copy`, `Hash`, `Eq`, `Ord`, and
of course `Debug`.

[`id::DeviceId`]: crate::id::DeviceId
[`id::BufferId`]: crate::id::BufferId

Each `Id` contains not only an index for the resource it denotes but
also a Backend indicating which `wgpu` backend it belongs to.

`Id`s also incorporate a generation number, for additional validation.

The resources to which identifiers refer are freed explicitly.
Attempting to use an identifier for a resource that has been freed
elicits an error result.

Eventually, we would like to remove numeric IDs from wgpu-core.
See <https://github.com/gfx-rs/wgpu/issues/5121>.

## Assigning ids to resources

The users of `wgpu_core` generally want resource ids to be assigned
in one of two ways:

- Users like `wgpu` want `wgpu_core` to assign ids to resources itself.
  For example, `wgpu` expects to call `Global::device_create_buffer`
  and have the return value indicate the newly created buffer's id.

- Users like Firefox want to allocate ids themselves, and pass
  `Global::device_create_buffer` and friends the id to assign the new
  resource.

To accommodate either pattern, `wgpu_core` methods that create
resources all expect an `id_in` argument that the caller can use to
specify the id, and they all return the id used. For example, the
declaration of `Global::device_create_buffer` looks like this:

```ignore
impl Global {
    /* ... */
    pub fn device_create_buffer<A: HalApi>(
        &self,
        device_id: id::DeviceId,
        desc: &resource::BufferDescriptor,
        id_in: Input<G>,
    ) -> (id::BufferId, Option<resource::CreateBufferError>) {
        /* ... */
    }
    /* ... */
}
```

Users that want to assign resource ids themselves pass in the id they
want as the `id_in` argument, whereas users that want `wgpu_core`
itself to choose ids always pass `()`. In either case, the id
ultimately assigned is returned as the first element of the tuple.

Producing true identifiers from `id_in` values is the job of an
[`crate::identity::IdentityManager`] or ids will be received from outside through `Option<Id>` arguments.

## Id allocation and streaming

Perhaps surprisingly, allowing users to assign resource ids themselves
enables major performance improvements in some applications.

The `wgpu_core` API is designed for use by Firefox's [WebGPU]
implementation. For security, web content and GPU use must be kept
segregated in separate processes, with all interaction between them
mediated by an inter-process communication protocol. As web content uses
the WebGPU API, the content process sends messages to the GPU process,
which interacts with the platform's GPU APIs on content's behalf,
occasionally sending results back.

In a classic Rust API, a resource allocation function takes parameters
describing the resource to create, and if creation succeeds, it returns
the resource id in a `Result::Ok` value. However, this design is a poor
fit for the split-process design described above: content must wait for
the reply to its buffer-creation message (say) before it can know which
id it can use in the next message that uses that buffer. On a common
usage pattern, the classic Rust design imposes the latency of a full
cross-process round trip.

We can avoid incurring these round-trip latencies simply by letting the
content process assign resource ids itself. With this approach, content
can choose an id for the new buffer, send a message to create the
buffer, and then immediately send the next message operating on that
buffer, since it already knows its id. Allowing content and GPU process
activity to be pipelined greatly improves throughput.

To help propagate errors correctly in this style of usage, when resource
creation fails, the id supplied for that resource is marked to indicate
as much, allowing subsequent operations using that id to be properly
flagged as errors as well.

[`process`]: crate::identity::IdentityManager::process
[`Id<R>`]: crate::id::Id
[wrapped in a mutex]: trait.IdentityHandler.html#impl-IdentityHandler%3CI%3E-for-Mutex%3CIdentityManager%3E
[WebGPU]: https://www.w3.org/TR/webgpu/

## IDs and tracing

As of `wgpu` v27, commands are encoded all at once when
`CommandEncoder::finish` is called, not when the encoding methods are
called for each command. This implies storing a representation of the
commands in memory until `finish` is called.  `Arc`s are more suitable
for this purpose than numeric ids. Rather than redundantly store both
`Id`s and `Arc`s, tracing has been changed to work with `Arc`s. The
serialized trace identifies resources by the integer value of
`Arc::as_ptr`. These IDs have the type [`crate::id::PointerId`]. The
trace player uses hash maps to go from `PointerId`s to `Arc`s
when replaying a trace.




## Module: id



## Module: identity



## wgpu_core::impl_labeled

*Declarative Macro*

```rust
macro_rules! impl_labeled {
    ($ty:ident) => { ... };
}
```



## wgpu_core::impl_parent_device

*Declarative Macro*

```rust
macro_rules! impl_parent_device {
    ($ty:ident) => { ... };
}
```



## wgpu_core::impl_resource_type

*Declarative Macro*

```rust
macro_rules! impl_resource_type {
    ($ty:ident) => { ... };
}
```



## wgpu_core::impl_storage_item

*Declarative Macro*

```rust
macro_rules! impl_storage_item {
    ($ty:ident) => { ... };
}
```



## wgpu_core::impl_trackable

*Declarative Macro*

```rust
macro_rules! impl_trackable {
    ($ty:ident) => { ... };
}
```



## Module: instance



## Module: limits

Functionality related to device and adapter limits.

# Limit Bucketing

Web browsers make various information about their operating environment
available to content to provide a better experience. For example, content is
able to detect whether the device has a touch-screen, in order to provide an
appropriate user interface.

[Browser fingerprinting][bfp] employs this information for the purpose of
constructing a unique "fingerprint" value that is unique to a single browser
or shared among a relatively small number of browsers. Fingerprinting can be
used for various purposes, including to identify and track users across
different websites.

Limit bucketing can reduce the ability to fingerprint users based on GPU
hardware characteristics when using `wgpu` in applications like a web
browser.

When limit bucketing is enabled, the adapter limits offered by `wgpu` do not
necessarily reflect the exact capabilities of the hardware. Instead, the
hardware capabilities are rounded down to one of several pre-defined buckets.
The goal of doing this is for there to be enough devices assigned to each
bucket that knowledge of which bucket applies is minimally useful for
fingerprinting.

Limit bucketing may be requested by setting `apply_limit_buckets` in
[`wgt::RequestAdapterOptions`] or by setting `apply_limit_buckets` to
true when calling [`enumerate_adapters`].

If your application does not expose `wgpu` to untrusted content, limit
bucketing is not necessary.

[bfp]: https://support.mozilla.org/en-US/kb/firefox-protection-against-fingerprinting
[`enumerate_adapters`]: `crate::instance::Instance::enumerate_adapters`



## Module: pipeline



## Module: present

 Presentation.

## Lifecycle

Whenever a submission detects the use of any surface texture, it adds it to the device
tracker for the duration of the submission (temporarily, while recording).
It's added with `UNINITIALIZED` state and transitioned into `empty()` state.
When this texture is presented, we remove it from the device tracker as well as
extract it from the hub.
!



## Module: ray_tracing



## Module: registry



## Module: resource



## Module: storage



## Module: validation



