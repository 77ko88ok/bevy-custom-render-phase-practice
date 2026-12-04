**moxcms > trc**

# Module: trc

## Contents

**Structs**

- [`ParametricCurve`](#parametriccurve)

**Enums**

- [`ToneReprCurve`](#tonereprcurve)

**Functions**

- [`curve_from_gamma`](#curve_from_gamma) - Creates Tone Reproduction curve from gamma

**Traits**

- [`ToneCurveEvaluator`](#tonecurveevaluator)

---

## moxcms::trc::ParametricCurve

*Struct*

**Fields:**
- `g: f32`
- `a: f32`
- `b: f32`
- `c: f32`
- `d: f32`
- `e: f32`
- `f: f32`

**Methods:**

- `fn new(params: &[f32]) -> Option<ParametricCurve>`
- `fn eval(self: &Self, x: f32) -> f32`
- `fn invert(self: &Self) -> Option<ParametricCurve>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## moxcms::trc::ToneCurveEvaluator

*Trait*

**Methods:**

- `evaluate_tristimulus`
- `evaluate_value`



## moxcms::trc::ToneReprCurve

*Enum*

**Variants:**
- `Lut(Vec<u16>)`
- `Parametric(Vec<f32>)`

**Methods:**

- `fn inverse(self: &Self) -> Result<ToneReprCurve, CmsError>`
- `fn make_linear_evaluator(self: &Self) -> Result<Box<dyn ToneCurveEvaluator>, CmsError>` - Creates tone curve evaluator
- `fn make_cicp_linear_evaluator(transfer_characteristics: TransferCharacteristics) -> Result<Box<dyn ToneCurveEvaluator>, CmsError>` - Creates tone curve evaluator from transfer characteristics
- `fn make_gamma_evaluator(self: &Self) -> Result<Box<dyn ToneCurveEvaluator>, CmsError>` - Creates tone curve inverse evaluator
- `fn make_cicp_gamma_evaluator(transfer_characteristics: TransferCharacteristics) -> Result<Box<dyn ToneCurveEvaluator>, CmsError>` - Creates tone curve inverse evaluator from transfer characteristics

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **TryFrom**
  - `fn try_from(value: TransferCharacteristics) -> Result<Self, <Self as >::Error>` - See [ICC.1:2010](https://www.color.org/specification/ICC1v43_2010-12.pdf)



## moxcms::trc::curve_from_gamma

*Function*

Creates Tone Reproduction curve from gamma

```rust
fn curve_from_gamma(gamma: f32) -> ToneReprCurve
```



