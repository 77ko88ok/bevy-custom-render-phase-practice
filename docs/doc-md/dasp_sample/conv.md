**dasp_sample > conv**

# Module: conv

## Contents

**Modules**

- [`f32`](#f32)
- [`f64`](#f64)
- [`i16`](#i16)
- [`i24`](#i24)
- [`i32`](#i32)
- [`i48`](#i48)
- [`i64`](#i64)
- [`i8`](#i8)
- [`u16`](#u16)
- [`u24`](#u24)
- [`u32`](#u32)
- [`u48`](#u48)
- [`u64`](#u64)
- [`u8`](#u8)

**Traits**

- [`Duplex`](#duplex) - Sample types which may be converted to and from some type `S`.
- [`FromSample`](#fromsample) - Similar to the std `From` trait, but specifically for converting between sample types.
- [`ToSample`](#tosample) - Similar to the std `Into` trait, but specifically for converting between sample types.

---

## dasp_sample::conv::Duplex

*Trait*

Sample types which may be converted to and from some type `S`.



## dasp_sample::conv::FromSample

*Trait*

Similar to the std `From` trait, but specifically for converting between sample types.

We use this trait to be generic over the `Sample::to_sample` and `Sample::from_sample` methods.

**Methods:**

- `from_sample_`



## dasp_sample::conv::ToSample

*Trait*

Similar to the std `Into` trait, but specifically for converting between sample types.

This trait has a blanket implementation for all types that implement
[`FromSample`](./trait.FromSample.html).

**Methods:**

- `to_sample_`



## Module: f32



## Module: f64



## Module: i16



## Module: i24



## Module: i32



## Module: i48



## Module: i64



## Module: i8



## Module: u16



## Module: u24



## Module: u32



## Module: u48



## Module: u64



## Module: u8



