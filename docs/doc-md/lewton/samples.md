**lewton > samples**

# Module: samples

## Contents

**Structs**

- [`InterleavedSamples`](#interleavedsamples) - A packet of multi-channel interleaved samples

**Traits**

- [`Sample`](#sample) - Trait representing a single sample
- [`Samples`](#samples) - Trait for a packet of multiple samples

---

## lewton::samples::InterleavedSamples

*Struct*

A packet of multi-channel interleaved samples

**Generic Parameters:**
- S

**Fields:**
- `samples: Vec<S>`
- `channel_count: usize`

**Trait Implementations:**

- **Samples**
  - `fn num_samples(self: &Self) -> usize`
  - `fn truncate(self: & mut Self, limit: usize)`
  - `fn from_floats(floats: Vec<Vec<f32>>) -> Self`



## lewton::samples::Sample

*Trait*

Trait representing a single sample

**Methods:**

- `from_float`



## lewton::samples::Samples

*Trait*

Trait for a packet of multiple samples

**Methods:**

- `num_samples`
- `truncate`
- `from_floats`



