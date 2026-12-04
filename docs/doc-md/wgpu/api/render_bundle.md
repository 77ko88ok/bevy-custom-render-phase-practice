**wgpu > api > render_bundle**

# Module: api::render_bundle

## Contents

**Structs**

- [`RenderBundle`](#renderbundle) - Pre-prepared reusable bundle of GPU operations.

**Type Aliases**

- [`RenderBundleDescriptor`](#renderbundledescriptor) - Describes a [`RenderBundle`].

---

## wgpu::api::render_bundle::RenderBundle

*Struct*

Pre-prepared reusable bundle of GPU operations.

It only supports a handful of render commands, but it makes them reusable. Executing a
[`RenderBundle`] is often more efficient than issuing the underlying commands manually.

It can be created by use of a [`RenderBundleEncoder`], and executed onto a [`CommandEncoder`]
using [`RenderPass::execute_bundles`].

Corresponds to [WebGPU `GPURenderBundle`](https://gpuweb.github.io/gpuweb/#render-bundle).

**Traits:** Eq

**Trait Implementations:**

- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## wgpu::api::render_bundle::RenderBundleDescriptor

*Type Alias*: `wgt::RenderBundleDescriptor<Label<'a>>`

Describes a [`RenderBundle`].

For use with [`RenderBundleEncoder::finish`].

Corresponds to [WebGPU `GPURenderBundleDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpurenderbundledescriptor).



