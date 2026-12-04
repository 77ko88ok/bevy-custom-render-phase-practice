**naga > valid > expression**

# Module: valid::expression

## Contents

**Enums**

- [`ConstExpressionError`](#constexpressionerror)
- [`ExpressionError`](#expressionerror)
- [`LiteralError`](#literalerror)

**Functions**

- [`check_literal_value`](#check_literal_value)

---

## naga::valid::expression::ConstExpressionError

*Enum*

**Variants:**
- `NonConstOrOverride`
- `NonFullyEvaluatedConst`
- `Compose(super::ComposeError)`
- `InvalidSplatType(crate::arena::Handle<crate::Expression>)`
- `Type(crate::ResolveError)`
- `Literal(LiteralError)`
- `Width(super::type::WidthError)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: super::ComposeError) -> Self`
- **From**
  - `fn from(source: ResolveError) -> Self`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **From**
  - `fn from(source: super::type::WidthError) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: LiteralError) -> Self`



## naga::valid::expression::ExpressionError

*Enum*

**Variants:**
- `NotInScope`
- `InvalidBaseType(crate::arena::Handle<crate::Expression>)`
- `InvalidIndexType(crate::arena::Handle<crate::Expression>)`
- `NegativeIndex(crate::arena::Handle<crate::Expression>)`
- `IndexOutOfBounds(crate::arena::Handle<crate::Expression>, u32)`
- `FunctionArgumentDoesntExist(u32)`
- `InvalidPointerType(crate::arena::Handle<crate::Expression>)`
- `InvalidArrayType(crate::arena::Handle<crate::Expression>)`
- `InvalidRayQueryType(crate::arena::Handle<crate::Expression>)`
- `InvalidSplatType(crate::arena::Handle<crate::Expression>)`
- `InvalidVectorType(crate::arena::Handle<crate::Expression>)`
- `InvalidSwizzleComponent(crate::SwizzleComponent, crate::VectorSize)`
- `Compose(super::ComposeError)`
- `InvalidZeroValue(crate::arena::Handle<crate::Type>)`
- `IndexableLength(crate::IndexableLengthError)`
- `InvalidUnaryOperandType(crate::UnaryOperator, crate::arena::Handle<crate::Expression>)`
- `InvalidBinaryOperandTypes{ op: crate::BinaryOperator, lhs_expr: crate::arena::Handle<crate::Expression>, lhs_type: crate::TypeInner, rhs_expr: crate::arena::Handle<crate::Expression>, rhs_type: crate::TypeInner }`
- `SelectValuesTypeMismatch{ accept: crate::TypeInner, reject: crate::TypeInner }`
- `SelectConditionNotABool{ actual: crate::TypeInner }`
- `InvalidBooleanVector(crate::arena::Handle<crate::Expression>)`
- `InvalidFloatArgument(crate::arena::Handle<crate::Expression>)`
- `Type(crate::ResolveError)`
- `ExpectedGlobalVariable`
- `ExpectedGlobalOrArgument`
- `ExpectedBindingArrayType(crate::arena::Handle<crate::Type>)`
- `ExpectedImageType(crate::arena::Handle<crate::Type>)`
- `ExpectedSamplerType(crate::arena::Handle<crate::Type>)`
- `InvalidImageClass(crate::ImageClass)`
- `InvalidImageFormat(crate::StorageFormat)`
- `InvalidImageStorageAccess(crate::StorageAccess)`
- `InvalidDerivative`
- `InvalidImageArrayIndex`
- `InvalidImageSampleSelector`
- `MissingImageSampleSelector`
- `InvalidImageLevelSelector`
- `MissingImageLevelSelector`
- `InvalidImageArrayIndexType(crate::arena::Handle<crate::Expression>)`
- `InvalidImageOtherIndexType(crate::arena::Handle<crate::Expression>)`
- `InvalidImageCoordinateType(crate::ImageDimension, crate::arena::Handle<crate::Expression>)`
- `ComparisonSamplingMismatch{ image: crate::ImageClass, sampler: bool, has_ref: bool }`
- `InvalidSampleOffsetExprType`
- `InvalidSampleOffset(crate::ImageDimension, crate::arena::Handle<crate::Expression>)`
- `InvalidDepthReference(crate::arena::Handle<crate::Expression>)`
- `InvalidDepthSampleLevel`
- `InvalidGatherLevel`
- `InvalidGatherComponent(crate::SwizzleComponent)`
- `InvalidGatherDimension(crate::ImageDimension)`
- `InvalidSampleLevelExactType(crate::arena::Handle<crate::Expression>)`
- `InvalidSampleLevelBiasType(crate::arena::Handle<crate::Expression>)`
- `InvalidSampleLevelBiasDimension(crate::ImageDimension)`
- `InvalidSampleLevelGradientType(crate::ImageDimension, crate::arena::Handle<crate::Expression>)`
- `InvalidSampleClampCoordinateToEdge(alloc::string::String)`
- `InvalidCastArgument`
- `WrongArgumentCount(crate::MathFunction)`
- `InvalidArgumentType(crate::MathFunction, u32, crate::arena::Handle<crate::Expression>)`
- `InvalidWorkGroupUniformLoadResultType(crate::arena::Handle<crate::Type>)`
- `MissingCapabilities(super::Capabilities)`
- `Literal(LiteralError)`
- `UnsupportedWidth(crate::MathFunction, crate::ScalarKind, crate::Bytes)`
- `InvalidCooperativeOperand(crate::arena::Handle<crate::Expression>)`
- `ShiftAmountTooLarge{ lhs_type: crate::TypeInner, rhs_expr: crate::arena::Handle<crate::Expression> }`
- `DivideByZero`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: LiteralError) -> Self`
- **From**
  - `fn from(source: super::ComposeError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(source: ResolveError) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **From**
  - `fn from(source: IndexableLengthError) -> Self`



## naga::valid::expression::LiteralError

*Enum*

**Variants:**
- `NaN`
- `Infinity`
- `Width(super::type::WidthError)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`
- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: super::type::WidthError) -> Self`



## naga::valid::expression::check_literal_value

*Function*

```rust
fn check_literal_value(literal: crate::Literal) -> Result<(), LiteralError>
```



