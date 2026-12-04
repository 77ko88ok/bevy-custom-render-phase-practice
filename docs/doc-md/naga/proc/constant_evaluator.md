**naga > proc > constant_evaluator**

# Module: proc::constant_evaluator

## Contents

**Structs**

- [`ConstantEvaluator`](#constantevaluator) - A context for evaluating constant expressions.
- [`ExpressionKindTracker`](#expressionkindtracker)

**Enums**

- [`ConstantEvaluatorError`](#constantevaluatorerror)
- [`ExpressionKind`](#expressionkind)

---

## naga::proc::constant_evaluator::ConstantEvaluator

*Struct*

A context for evaluating constant expressions.

A `ConstantEvaluator` points at an expression arena to which it can append
newly evaluated expressions: you pass [`try_eval_and_append`] whatever kind
of Naga [`Expression`] you like, and if its value can be computed at compile
time, `try_eval_and_append` appends an expression representing the computed
value - a tree of [`Literal`], [`Compose`], [`ZeroValue`], and [`Swizzle`]
expressions - to the arena. See the [`try_eval_and_append`] method for details.

A `ConstantEvaluator` also holds whatever information we need to carry out
that evaluation: types, other constants, and so on.

[`try_eval_and_append`]: ConstantEvaluator::try_eval_and_append
[`Compose`]: Expression::Compose
[`ZeroValue`]: Expression::ZeroValue
[`Literal`]: Expression::Literal
[`Swizzle`]: Expression::Swizzle

**Generic Parameters:**
- 'a

**Methods:**

- `fn for_wgsl_module(module: &'a  mut crate::Module, global_expression_kind_tracker: &'a  mut ExpressionKindTracker, layouter: &'a  mut crate::proc::Layouter, in_override_ctx: bool) -> Self` - Return a [`ConstantEvaluator`] that will add expressions to `module`'s
- `fn for_glsl_module(module: &'a  mut crate::Module, global_expression_kind_tracker: &'a  mut ExpressionKindTracker, layouter: &'a  mut crate::proc::Layouter) -> Self` - Return a [`ConstantEvaluator`] that will add expressions to `module`'s
- `fn for_wgsl_function(module: &'a  mut crate::Module, expressions: &'a  mut Arena<Expression>, local_expression_kind_tracker: &'a  mut ExpressionKindTracker, layouter: &'a  mut crate::proc::Layouter, emitter: &'a  mut super::Emitter, block: &'a  mut crate::Block, is_const: bool) -> Self` - Return a [`ConstantEvaluator`] that will add expressions to `function`'s
- `fn for_glsl_function(module: &'a  mut crate::Module, expressions: &'a  mut Arena<Expression>, local_expression_kind_tracker: &'a  mut ExpressionKindTracker, layouter: &'a  mut crate::proc::Layouter, emitter: &'a  mut super::Emitter, block: &'a  mut crate::Block) -> Self` - Return a [`ConstantEvaluator`] that will add expressions to `function`'s
- `fn to_ctx(self: &Self) -> crate::proc::GlobalCtx`
- `fn try_eval_and_append(self: & mut Self, expr: Expression, span: Span) -> Result<Handle<Expression>, ConstantEvaluatorError>` - Try to evaluate `expr` at compile time.
- `fn cast(self: & mut Self, expr: Handle<Expression>, target: crate::Scalar, span: Span) -> Result<Handle<Expression>, ConstantEvaluatorError>` - Convert the scalar components of `expr` to `target`.
- `fn cast_array(self: & mut Self, expr: Handle<Expression>, target: crate::Scalar, span: Span) -> Result<Handle<Expression>, ConstantEvaluatorError>` - Convert the scalar leaves of  `expr` to `target`, handling arrays.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## naga::proc::constant_evaluator::ConstantEvaluatorError

*Enum*

**Variants:**
- `FunctionArg`
- `GlobalVariable`
- `LocalVariable`
- `InvalidArrayLengthArg`
- `ArrayLengthDynamic`
- `ArrayLengthOverridden`
- `Call`
- `WorkGroupUniformLoadResult`
- `Atomic`
- `Derivative`
- `Load`
- `ImageExpression`
- `RayQueryExpression`
- `SubgroupExpression`
- `InvalidAccessBase`
- `InvalidAccessIndex`
- `InvalidAccessIndexTy`
- `ArrayLength`
- `InvalidCastArg{ from: alloc::String, to: alloc::String }`
- `InvalidUnaryOpArg`
- `InvalidBinaryOpArgs`
- `InvalidMathArg`
- `InvalidMathArgCount(crate::MathFunction, usize, usize)`
- `InvalidMathArgValue(alloc::String)`
- `InvalidRelationalArg(crate::RelationalFunction)`
- `InvalidClamp`
- `InvalidVectorComposeLength{ expected: usize, actual: usize }`
- `InvalidVectorComposeComponent`
- `SplatScalarOnly`
- `SwizzleVectorOnly`
- `SwizzleOutOfBounds`
- `TypeNotConstructible`
- `SubexpressionsAreNotConstant`
- `NotImplemented(alloc::String)`
- `Overflow(alloc::String)`
- `AutomaticConversionLossy{ value: alloc::String, to_type: &'static str }`
- `DivisionByZero`
- `RemainderByZero`
- `ShiftedMoreThan32Bits`
- `Literal(crate::valid::LiteralError)`
- `Override`
- `RuntimeExpr`
- `OverrideExpr`
- `SelectScalarConditionNotABool`
- `SelectVecRejectAcceptSizeMismatch{ reject: crate::VectorSize, accept: crate::VectorSize }`
- `SelectConditionNotAVecBool`
- `SelectConditionVecSizeMismatch`
- `SelectAcceptRejectTypeMismatch`
- `CooperativeOperation`
- `TypeTooLarge(crate::Handle<crate::Type>)`

**Trait Implementations:**

- **Error**
  - `fn source(self: &Self) -> ::core::option::Option<&dyn ::thiserror::__private21::Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **From**
  - `fn from(source: crate::valid::LiteralError) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, __formatter: & mut ::core::fmt::Formatter) -> ::core::fmt::Result`



## naga::proc::constant_evaluator::ExpressionKind

*Enum*

**Variants:**
- `Const`
- `Override`
- `Runtime`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## naga::proc::constant_evaluator::ExpressionKindTracker

*Struct*

**Methods:**

- `fn new() -> Self`
- `fn force_non_const(self: & mut Self, value: Handle<Expression>)` - Forces the the expression to not be const
- `fn insert(self: & mut Self, value: Handle<Expression>, expr_type: ExpressionKind)`
- `fn is_const(self: &Self, h: Handle<Expression>) -> bool`
- `fn is_const_or_override(self: &Self, h: Handle<Expression>) -> bool`
- `fn from_arena(arena: &Arena<Expression>) -> Self`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



