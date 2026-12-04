**wgsl_types > error**

# Module: error

## Contents

**Enums**

- [`Error`](#error) - The global error struct.

---

## wgsl_types::error::Error

*Enum*

The global error struct.

**Variants:**
- `Todo(String)`
- `Unreachable`
- `NotScalar(crate::Type)`
- `NotConstructible(crate::Type)`
- `SampledType(crate::Type)`
- `UnknownType(String)`
- `UnexpectedTemplate(String)`
- `MissingTemplate(&'static str)`
- `WriteRefType(crate::Type, crate::Type)`
- `NotWrite`
- `NotRead`
- `NotReadWrite`
- `PtrHandle`
- `PtrVecComp`
- `Conversion(crate::Type, crate::Type)`
- `ConvOverflow(crate::inst::LiteralInstance, crate::Type)`
- `Component(crate::Type, String)`
- `NotIndexable(crate::Type)`
- `OutOfBounds(usize, crate::Type, usize)`
- `Unary(crate::UnaryOperator, crate::Type)`
- `Binary(crate::BinaryOperator, crate::Type, crate::Type)`
- `CompwiseBinary(crate::Type, crate::Type)`
- `AddOverflow`
- `SubOverflow`
- `MulOverflow`
- `DivByZero`
- `RemZeroDiv`
- `ShlOverflow(u32, crate::inst::LiteralInstance)`
- `ShrOverflow(u32, crate::inst::LiteralInstance)`
- `Signature(crate::CallSignature)`
- `Builtin(&'static str)`
- `TemplateArgs(&'static str)`
- `ParamCount(String, usize, usize)`
- `ParamType(crate::Type, crate::Type)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, fmt: & mut std::fmt::Formatter) -> std::fmt::Result`



