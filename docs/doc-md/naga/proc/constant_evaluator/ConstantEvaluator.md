**naga > proc > constant_evaluator > ConstantEvaluator**

# Module: proc::constant_evaluator::ConstantEvaluator

## Contents

**Functions**

- [`cast`](#cast) - Convert the scalar components of `expr` to `target`.
- [`try_eval_and_append`](#try_eval_and_append) - Try to evaluate `expr` at compile time.

---

## naga::proc::constant_evaluator::ConstantEvaluator::cast

*Function*

Convert the scalar components of `expr` to `target`.

Treat `span` as the location of the resulting expression.

```rust
fn cast(self: & mut Self, expr: Handle<Expression>, target: crate::Scalar, span: Span) -> Result<Handle<Expression>, ConstantEvaluatorError>
```



## naga::proc::constant_evaluator::ConstantEvaluator::try_eval_and_append

*Function*

Try to evaluate `expr` at compile time.

The `expr` argument can be any sort of Naga [`Expression`] you like. If
we can determine its value at compile time, we append an expression
representing its value - a tree of [`Literal`], [`Compose`],
[`ZeroValue`], and [`Swizzle`] expressions - to the expression arena
`self` contributes to.

If `expr`'s value cannot be determined at compile time, and `self` is
contributing to some function's expression arena, then append `expr` to
that arena unchanged (and thus unevaluated). Otherwise, `self` must be
contributing to the module's constant expression arena; since `expr`'s
value is not a constant, return an error.

We only consider `expr` itself, without recursing into its operands. Its
operands must all have been produced by prior calls to
`try_eval_and_append`, to ensure that they have already been reduced to
an evaluated form if possible.

[`Literal`]: Expression::Literal
[`Compose`]: Expression::Compose
[`ZeroValue`]: Expression::ZeroValue
[`Swizzle`]: Expression::Swizzle

```rust
fn try_eval_and_append(self: & mut Self, expr: Expression, span: Span) -> Result<Handle<Expression>, ConstantEvaluatorError>
```



