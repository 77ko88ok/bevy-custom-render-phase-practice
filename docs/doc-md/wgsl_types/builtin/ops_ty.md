**wgsl_types > builtin > ops_ty**

# Module: builtin::ops_ty

## Contents

**Functions**

- [`type_binary_op`](#type_binary_op) - Compute the return type of a binary operator expression.
- [`type_unary_op`](#type_unary_op) - Compute the return type of a unary operator expression.

---

## wgsl_types::builtin::ops_ty::type_binary_op

*Function*

Compute the return type of a binary operator expression.

```rust
fn type_binary_op(op: crate::BinaryOperator, lhs: &crate::Type, rhs: &crate::Type) -> Result<crate::Type, crate::Error>
```



## wgsl_types::builtin::ops_ty::type_unary_op

*Function*

Compute the return type of a unary operator expression.

```rust
fn type_unary_op(operator: crate::UnaryOperator, operand: &crate::Type) -> Result<crate::Type, crate::Error>
```



