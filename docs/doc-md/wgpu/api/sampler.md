**wgpu > api > sampler**

# Module: api::sampler

## Contents

**Structs**

- [`Sampler`](#sampler) - Handle to a sampler.

**Type Aliases**

- [`SamplerDescriptor`](#samplerdescriptor) - Describes a [`Sampler`].

---

## wgpu::api::sampler::Sampler

*Struct*

Handle to a sampler.

A `Sampler` object defines how a pipeline will sample from a [`TextureView`]. Samplers define
image filters (including anisotropy) and address (wrapping) modes, among other things. See
the documentation for [`SamplerDescriptor`] for more information.

It can be created with [`Device::create_sampler`].

Corresponds to [WebGPU `GPUSampler`](https://gpuweb.github.io/gpuweb/#sampler-interface).

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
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



## wgpu::api::sampler::SamplerDescriptor

*Type Alias*: `wgt::SamplerDescriptor<Label<'a>>`

Describes a [`Sampler`].

For use with [`Device::create_sampler`].

Corresponds to [WebGPU `GPUSamplerDescriptor`](
https://gpuweb.github.io/gpuweb/#dictdef-gpusamplerdescriptor).



