**wgsl_types > builtin > call**

# Module: builtin::call

## Contents

**Functions**

- [`abs`](#abs) - `abs()` builtin function.
- [`acos`](#acos) - `acos()` builtin function.
- [`acosh`](#acosh) - `acosh()` builtin function.
- [`all`](#all) - `all()` builtin function.
- [`any`](#any) - `any()` builtin function.
- [`arrayLength`](#arraylength) - `arrayLength()` builtin function.
- [`asin`](#asin) - `asin()` builtin function.
- [`asinh`](#asinh) - `asinh()` builtin function.
- [`atan`](#atan) - `atan()` builtin function.
- [`atan2`](#atan2) - `atan2()` builtin function.
- [`atanh`](#atanh) - `atanh()` builtin function.
- [`atomicAdd`](#atomicadd) - `atomicAdd()` builtin function.
- [`atomicAnd`](#atomicand) - `atomicAnd()` builtin function.
- [`atomicCompareExchangeWeak`](#atomiccompareexchangeweak) - `atomicCompareExchangeWeak()` builtin function.
- [`atomicExchange`](#atomicexchange) - `atomicExchange()` builtin function.
- [`atomicLoad`](#atomicload) - `atomicLoad()` builtin function.
- [`atomicMax`](#atomicmax) - `atomicMax()` builtin function.
- [`atomicMin`](#atomicmin) - `atomicMin()` builtin function.
- [`atomicOr`](#atomicor) - `atomicOr()` builtin function.
- [`atomicStore`](#atomicstore) - `atomicStore()` builtin function.
- [`atomicSub`](#atomicsub) - `atomicSub()` builtin function.
- [`atomicXor`](#atomicxor) - `atomicXor()` builtin function.
- [`bitcast_t`](#bitcast_t) - `bitcast<T>()` builtin function.
- [`ceil`](#ceil) - `ceil()` builtin function.
- [`clamp`](#clamp) - `clamp()` builtin function.
- [`cos`](#cos) - `cos()` builtin function.
- [`cosh`](#cosh) - `cosh()` builtin function.
- [`countLeadingZeros`](#countleadingzeros) - `countLeadingZeros()` builtin function.
- [`countOneBits`](#countonebits) - `countOneBits()` builtin function.
- [`countTrailingZeros`](#counttrailingzeros) - `countTrailingZeros()` builtin function.
- [`cross`](#cross) - `cross()` builtin function.
- [`degrees`](#degrees) - `degrees()` builtin function.
- [`determinant`](#determinant) - TODO: This built-in is not implemented!
- [`distance`](#distance) - `distance()` builtin function.
- [`dot`](#dot) - `dot()` builtin function.
- [`dot4I8Packed`](#dot4i8packed) - TODO: This built-in is not implemented!
- [`dot4U8Packed`](#dot4u8packed) - TODO: This built-in is not implemented!
- [`exp`](#exp) - `exp()` builtin function.
- [`exp2`](#exp2) - `exp2()` builtin function.
- [`extractBits`](#extractbits) - TODO: This built-in is not implemented!
- [`faceForward`](#faceforward) - TODO: This built-in is not implemented!
- [`firstLeadingBit`](#firstleadingbit) - TODO: This built-in is not implemented!
- [`firstTrailingBit`](#firsttrailingbit) - TODO: This built-in is not implemented!
- [`floor`](#floor) - `floor()` builtin function.
- [`fma`](#fma) - TODO: This built-in is not implemented!
- [`fract`](#fract) - `fract()` builtin function.
- [`frexp`](#frexp) - `frexp()` builtin function.
- [`insertBits`](#insertbits) - TODO: This built-in is not implemented!
- [`inverseSqrt`](#inversesqrt) - `inverseSqrt()` builtin function.
- [`ldexp`](#ldexp) - `ldexp()` builtin function.
- [`length`](#length) - `length()` builtin function.
- [`log`](#log) - `log()` builtin function.
- [`log2`](#log2) - `log2()` builtin function.
- [`max`](#max) - `max()` builtin function.
- [`min`](#min) - `min()` builtin function.
- [`mix`](#mix) - `mix()` builtin function.
- [`modf`](#modf) - TODO: This built-in is not implemented!
- [`normalize`](#normalize) - `normalize()` builtin function.
- [`pack2x16float`](#pack2x16float) - `pack2x16float()` builtin function.
- [`pack2x16snorm`](#pack2x16snorm) - `pack2x16snorm()` builtin function.
- [`pack2x16unorm`](#pack2x16unorm) - `pack2x16unorm()` builtin function.
- [`pack4x8snorm`](#pack4x8snorm) - `pack4x8snorm()` builtin function.
- [`pack4x8unorm`](#pack4x8unorm) - `pack4x8unorm()` builtin function.
- [`pack4xI8`](#pack4xi8) - `pack4xI8()` builtin function.
- [`pack4xI8Clamp`](#pack4xi8clamp) - `pack4xI8Clamp()` builtin function.
- [`pack4xU8`](#pack4xu8) - `pack4xU8()` builtin function.
- [`pack4xU8Clamp`](#pack4xu8clamp) - `pack4xU8Clamp()` builtin function.
- [`pow`](#pow) - `pow()` builtin function.
- [`quantizeToF16`](#quantizetof16) - TODO: This built-in is not implemented!
- [`radians`](#radians) - `radians()` builtin function.
- [`reflect`](#reflect) - TODO: This built-in is not implemented!
- [`refract`](#refract) - TODO: This built-in is not implemented!
- [`reverseBits`](#reversebits) - TODO: This built-in is not implemented!
- [`round`](#round) - `round()` builtin function.
- [`saturate`](#saturate) - `saturate()` builtin function.
- [`select`](#select) - `select()` builtin function.
- [`sign`](#sign) - `sign()` builtin function.
- [`sin`](#sin) - `sin()` builtin function.
- [`sinh`](#sinh) - `sinh()` builtin function.
- [`smoothstep`](#smoothstep) - TODO: This built-in is not implemented!
- [`sqrt`](#sqrt) - `sqrt()` builtin function.
- [`step`](#step) - `step()` builtin function.
- [`tan`](#tan) - `tan()` builtin function.
- [`tanh`](#tanh) - `tanh()` builtin function.
- [`transpose`](#transpose) - `transpose()` builtin function.
- [`trunc`](#trunc) - `trunc()` builtin function.
- [`unpack2x16float`](#unpack2x16float) - `unpack2x16float()` builtin function.
- [`unpack2x16snorm`](#unpack2x16snorm) - `unpack2x16snorm()` builtin function.
- [`unpack2x16unorm`](#unpack2x16unorm) - `unpack2x16unorm()` builtin function.
- [`unpack4x8snorm`](#unpack4x8snorm) - `unpack4x8snorm()` builtin function.
- [`unpack4x8unorm`](#unpack4x8unorm) - `unpack4x8unorm()` builtin function.
- [`unpack4xI8`](#unpack4xi8) - `unpack4xI8()` builtin function.
- [`unpack4xU8`](#unpack4xu8) - `unpack4xU8()` builtin function.

---

## wgsl_types::builtin::call::abs

*Function*

`abs()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#abs-float-builtin>

```rust
fn abs(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::acos

*Function*

`acos()` builtin function.

NOTE: the function returns NaN as an "indeterminate value" if computed out of domain

Reference: <https://www.w3.org/TR/WGSL/#acos-builtin>

```rust
fn acos(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::acosh

*Function*

`acosh()` builtin function.

NOTE: the function returns NaN as an "indeterminate value" if computed out of domain

Reference: <https://www.w3.org/TR/WGSL/#acosh-builtin>

```rust
fn acosh(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::all

*Function*

`all()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#all-builtin>

```rust
fn all(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::any

*Function*

`any()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#any-builtin>

```rust
fn any(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::arrayLength

*Function*

`arrayLength()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#arrayLength-builtin>

```rust
fn arrayLength(p: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::asin

*Function*

`asin()` builtin function.

NOTE: the function returns NaN as an "indeterminate value" if computed out of domain

Reference: <https://www.w3.org/TR/WGSL/#asin-builtin>

```rust
fn asin(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::asinh

*Function*

`asinh()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#asinh-builtin>

```rust
fn asinh(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atan

*Function*

`atan()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atan-builtin>

```rust
fn atan(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atan2

*Function*

`atan2()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atan2-builtin>

```rust
fn atan2(y: &crate::Instance, x: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atanh

*Function*

`atanh()` builtin function.

NOTE: the function returns NaN as an "indeterminate value" if computed out of domain

Reference: <https://www.w3.org/TR/WGSL/#atanh-builtin>

```rust
fn atanh(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicAdd

*Function*

`atomicAdd()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicSub-builtin>

```rust
fn atomicAdd(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicAnd

*Function*

`atomicAnd()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicAnd-builtin>

```rust
fn atomicAnd(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicCompareExchangeWeak

*Function*

`atomicCompareExchangeWeak()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicCompareExchangeWeak-builtin>

```rust
fn atomicCompareExchangeWeak(atomic_ptr: &crate::Instance, cmp: &crate::Instance, v: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicExchange

*Function*

`atomicExchange()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicExchange-builtin>

```rust
fn atomicExchange(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicLoad

*Function*

`atomicLoad()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicLoad-builtin>

```rust
fn atomicLoad(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicMax

*Function*

`atomicMax()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicMax-builtin>

```rust
fn atomicMax(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicMin

*Function*

`atomicMin()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicMin-builtin>

```rust
fn atomicMin(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicOr

*Function*

`atomicOr()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicOr-builtin>

```rust
fn atomicOr(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicStore

*Function*

`atomicStore()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicStore-builtin>

```rust
fn atomicStore(e1: &crate::Instance, e2: &crate::Instance) -> Result<(), crate::Error>
```



## wgsl_types::builtin::call::atomicSub

*Function*

`atomicSub()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicSub-builtin>

```rust
fn atomicSub(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::atomicXor

*Function*

`atomicXor()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#atomicXor-builtin>

```rust
fn atomicXor(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::bitcast_t

*Function*

`bitcast<T>()` builtin function.

Expects `tplt_ty` to be valid (a numeric scalar or vector).

Reference: <https://www.w3.org/TR/WGSL/#bitcast-builtin>

```rust
fn bitcast_t(tplt_ty: &crate::Type, e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::ceil

*Function*

`ceil()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#ceil-builtin>

```rust
fn ceil(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::clamp

*Function*

`clamp()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#clamp>

```rust
fn clamp(e: &crate::Instance, low: &crate::Instance, high: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::cos

*Function*

`cos()` builtin function.

NOTE: the function returns NaN as an "indeterminate value" if computed out of domain

Reference: <https://www.w3.org/TR/WGSL/#cos-builtin>

```rust
fn cos(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::cosh

*Function*

`cosh()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#cosh-builtin>

```rust
fn cosh(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::countLeadingZeros

*Function*

`countLeadingZeros()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#countLeadingZeros-builtin>

```rust
fn countLeadingZeros(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::countOneBits

*Function*

`countOneBits()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#countOneBits-builtin>

```rust
fn countOneBits(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::countTrailingZeros

*Function*

`countTrailingZeros()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#countTrailingZeros-builtin>

```rust
fn countTrailingZeros(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::cross

*Function*

`cross()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#cross-builtin>

```rust
fn cross(a: &crate::Instance, b: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::degrees

*Function*

`degrees()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#degrees-builtin>

```rust
fn degrees(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::determinant

*Function*

TODO: This built-in is not implemented!

```rust
fn determinant(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::distance

*Function*

`distance()` builtin function.

NOTE: the function returns an error if computed out of domain

Reference: <https://www.w3.org/TR/WGSL/#distance-builtin>

```rust
fn distance(e1: &crate::Instance, e2: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::dot

*Function*

`dot()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#dot-builtin>

```rust
fn dot(e1: &crate::Instance, e2: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::dot4I8Packed

*Function*

TODO: This built-in is not implemented!

```rust
fn dot4I8Packed(_a1: &crate::Instance, _a2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::dot4U8Packed

*Function*

TODO: This built-in is not implemented!

```rust
fn dot4U8Packed(_a1: &crate::Instance, _a2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::exp

*Function*

`exp()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#exp-builtin>

```rust
fn exp(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::exp2

*Function*

`exp2()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#exp2-builtin>

```rust
fn exp2(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::extractBits

*Function*

TODO: This built-in is not implemented!

```rust
fn extractBits(_a1: &crate::Instance, _a2: &crate::Instance, _a3: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::faceForward

*Function*

TODO: This built-in is not implemented!

```rust
fn faceForward(_a1: &crate::Instance, _a2: &crate::Instance, _a3: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::firstLeadingBit

*Function*

TODO: This built-in is not implemented!

```rust
fn firstLeadingBit(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::firstTrailingBit

*Function*

TODO: This built-in is not implemented!

```rust
fn firstTrailingBit(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::floor

*Function*

`floor()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#floor-builtin>

```rust
fn floor(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::fma

*Function*

TODO: This built-in is not implemented!

```rust
fn fma(_a1: &crate::Instance, _a2: &crate::Instance, _a3: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::fract

*Function*

`fract()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#fract-builtin>

```rust
fn fract(e: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::frexp

*Function*

`frexp()` builtin function.

TODO: This built-in is only partially implemented.

Reference: <https://www.w3.org/TR/WGSL/#frexp-builtin>

```rust
fn frexp(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::insertBits

*Function*

TODO: This built-in is not implemented!

```rust
fn insertBits(_a1: &crate::Instance, _a2: &crate::Instance, _a3: &crate::Instance, _a4: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::inverseSqrt

*Function*

`inverseSqrt()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#inverseSqrt-builtin>

```rust
fn inverseSqrt(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::ldexp

*Function*

`ldexp()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#ldexp-builtin>

```rust
fn ldexp(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::length

*Function*

`length()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#length-builtin>

```rust
fn length(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::log

*Function*

`log()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#log-builtin>

```rust
fn log(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::log2

*Function*

`log2()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#log2-builtin>

```rust
fn log2(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::max

*Function*

`max()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#max-builtin>

```rust
fn max(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::min

*Function*

`min()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#min-builtin>

```rust
fn min(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::mix

*Function*

`mix()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#mix-builtin>

```rust
fn mix(e1: &crate::Instance, e2: &crate::Instance, e3: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::modf

*Function*

TODO: This built-in is not implemented!

```rust
fn modf(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::normalize

*Function*

`normalize()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#normalize-builtin>

```rust
fn normalize(e: &crate::Instance, stage: crate::ShaderStage) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack2x16float

*Function*

`pack2x16float()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack2x16float-builtin>

```rust
fn pack2x16float(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack2x16snorm

*Function*

`pack2x16snorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack2x16snorm-builtin>

```rust
fn pack2x16snorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack2x16unorm

*Function*

`pack2x16unorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack2x16unorm-builtin>

```rust
fn pack2x16unorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack4x8snorm

*Function*

`pack4x8snorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack4x8snorm-builtin>

```rust
fn pack4x8snorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack4x8unorm

*Function*

`pack4x8unorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack4x8unorm-builtin>

```rust
fn pack4x8unorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack4xI8

*Function*

`pack4xI8()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack4xI8-builtin>

```rust
fn pack4xI8(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack4xI8Clamp

*Function*

`pack4xI8Clamp()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack4xI8Clamp-builtin>

```rust
fn pack4xI8Clamp(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack4xU8

*Function*

`pack4xU8()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack4xU8-builtin>

```rust
fn pack4xU8(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pack4xU8Clamp

*Function*

`pack4xU8Clamp()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pack4xU8Clamp-builtin>

```rust
fn pack4xU8Clamp(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::pow

*Function*

`pow()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#pow-builtin>

```rust
fn pow(e1: &crate::Instance, e2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::quantizeToF16

*Function*

TODO: This built-in is not implemented!

```rust
fn quantizeToF16(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::radians

*Function*

`radians()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#radians-builtin>

```rust
fn radians(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::reflect

*Function*

TODO: This built-in is not implemented!

```rust
fn reflect(_a1: &crate::Instance, _a2: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::refract

*Function*

TODO: This built-in is not implemented!

```rust
fn refract(_a1: &crate::Instance, _a2: &crate::Instance, _a3: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::reverseBits

*Function*

TODO: This built-in is not implemented!

```rust
fn reverseBits(_a1: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::round

*Function*

`round()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#round-builtin>

```rust
fn round(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::saturate

*Function*

`saturate()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#saturate-builtin>

```rust
fn saturate(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::select

*Function*

`select()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#select-builtin>

```rust
fn select(f: &crate::Instance, t: &crate::Instance, cond: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::sign

*Function*

`sign()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#sign-builtin>

```rust
fn sign(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::sin

*Function*

`sin()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#sin-builtin>

```rust
fn sin(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::sinh

*Function*

`sinh()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#sinh-builtin>

```rust
fn sinh(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::smoothstep

*Function*

TODO: This built-in is not implemented!

```rust
fn smoothstep(_low: &crate::Instance, _high: &crate::Instance, _x: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::sqrt

*Function*

`sqrt()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#sqrt-builtin>

```rust
fn sqrt(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::step

*Function*

`step()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#step-builtin>

```rust
fn step(edge: &crate::Instance, x: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::tan

*Function*

`tan()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#tan-builtin>

```rust
fn tan(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::tanh

*Function*

`tanh()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#tanh-builtin>

```rust
fn tanh(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::transpose

*Function*

`transpose()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#transpose-builtin>

```rust
fn transpose(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::trunc

*Function*

`trunc()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#trunc-builtin>

```rust
fn trunc(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack2x16float

*Function*

`unpack2x16float()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack2x16float-builtin>

```rust
fn unpack2x16float(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack2x16snorm

*Function*

`unpack2x16snorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack2x16snorm-builtin>

```rust
fn unpack2x16snorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack2x16unorm

*Function*

`unpack2x16unorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack2x16unorm-builtin>

```rust
fn unpack2x16unorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack4x8snorm

*Function*

`unpack4x8snorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack4x8snorm-builtin>

```rust
fn unpack4x8snorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack4x8unorm

*Function*

`unpack4x8unorm()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack4x8unorm-builtin>

```rust
fn unpack4x8unorm(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack4xI8

*Function*

`unpack4xI8()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack4xI8-builtin>

```rust
fn unpack4xI8(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



## wgsl_types::builtin::call::unpack4xU8

*Function*

`unpack4xU8()` builtin function.

Reference: <https://www.w3.org/TR/WGSL/#unpack4xU8-builtin>

```rust
fn unpack4xU8(e: &crate::Instance) -> Result<crate::Instance, crate::Error>
```



