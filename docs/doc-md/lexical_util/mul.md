**lexical_util > mul**

# Module: mul

## Contents

**Functions**

- [`mul`](#mul) - Multiply two unsigned, integral values, and return the high and low product.
- [`mulhi`](#mulhi) - Multiply two unsigned, integral values, and return the high product.

---

## lexical_util::mul::mul

*Function*

Multiply two unsigned, integral values, and return the high and low product.

The high product is the upper half of the product and the low product is the
lower half. The `full` type is the full type size, while the `half` type is
the type with exactly half the bits.

```rust
fn mul<Full, Half>(x: Full, y: Full) -> (Full, Full)
```



## lexical_util::mul::mulhi

*Function*

Multiply two unsigned, integral values, and return the high product.

The high product is the upper half of the product. The `full` type is the
full type size, while the `half` type is the type with exactly half the
bits.

```rust
fn mulhi<Full, Half>(x: Full, y: Full) -> Full
```



