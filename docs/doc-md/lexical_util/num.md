**lexical_util > num**

# Module: num

## Contents

**Functions**

- [`as_cast`](#as_cast) - Allows the high-level conversion of generic types as if `as` was used.

**Traits**

- [`AsCast`](#ascast) - An interface for casting between machine scalars, as if `as` was used.
- [`AsPrimitive`](#asprimitive) - Type that can be converted to [`primitive`] values with `as`.
- [`Float`](#float) - The trait for floating-point [`numbers`][`floats`].
- [`Integer`](#integer) - The base trait for all signed and unsigned [`integers`].
- [`Number`](#number) - The base trait for all numbers (integers and floating-point numbers).
- [`Primitive`](#primitive) - The base trait for all [`primitive`] types.
- [`SignedInteger`](#signedinteger) - The trait for types that support [`signed`] integral operations, that is,
- [`UnsignedInteger`](#unsignedinteger) - The trait for types that support [`unsigned`] integral operations, that is,

---

## lexical_util::num::AsCast

*Trait*

An interface for casting between machine scalars, as if `as` was used.

All values that the type can be cast to must be [`primitive`] values.

[`primitive`]: https://doc.rust-lang.org/rust-by-example/primitives.html

**Methods:**

- `as_cast`: Creates a number from another value that can be converted into



## lexical_util::num::AsPrimitive

*Trait*

Type that can be converted to [`primitive`] values with `as`.

[`primitive`]: https://doc.rust-lang.org/rust-by-example/primitives.html

**Methods:**

- `as_u8`: Convert the value to a [`u8`], as if by `value as u8`.
- `as_u16`: Convert the value to a [`u16`], as if by `value as u16`.
- `as_u32`: Convert the value to a [`u32`], as if by `value as u32`.
- `as_u64`: Convert the value to a [`u64`], as if by `value as u64`.
- `as_u128`: Convert the value to a [`u128`], as if by `value as u128`.
- `as_usize`: Convert the value to a [`usize`], as if by `value as usize`.
- `as_i8`: Convert the value to an [`i8`], as if by `value as i8`.
- `as_i16`: Convert the value to an [`i16`], as if by `value as i16`.
- `as_i32`: Convert the value to an [`i32`], as if by `value as i32`.
- `as_i64`: Convert the value to an [`i64`], as if by `value as i64`.
- `as_i128`: Convert the value to an [`i128`], as if by `value as i128`.
- `as_isize`: Convert the value to an [`isize`], as if by `value as isize`.
- `as_f32`: Convert the value to an [`f32`], as if by `value as f32`.
- `as_f64`: Convert the value to an [`f64`], as if by `value as f64`.
- `from_u32`: Convert the value from a [`u32`], as if by `value as _`.
- `from_u64`: Convert the value from a [`u64`], as if by `value as _`.



## lexical_util::num::Float

*Trait*

The trait for floating-point [`numbers`][`floats`].

Floating-point numbers are numbers that may contain a fraction
and are stored internally as the significant digits and an
exponent of base 2.

[`floats`]: https://en.wikipedia.org/wiki/Floating-point_arithmetic

**Methods:**

- `Unsigned`: Unsigned type of the same size.
- `ZERO`: A value equal to `0`.
- `ONE`: A value equal to `1`.
- `TWO`: A value equal to `2`.
- `MAX`: Largest finite value.
- `MIN`: Smallest finite value.
- `INFINITY`: Infinity (`∞`).
- `NEG_INFINITY`: Negative infinity (`−∞`).
- `NAN`: Not a Number (NaN).
- `BITS`: The size of this float type in bits.
- `SIGN_MASK`: Bitmask to extract the sign from the float.
- `EXPONENT_MASK`: Bitmask to extract the biased exponent, including the hidden bit.
- `HIDDEN_BIT_MASK`: Bitmask to extract the hidden bit in the exponent, which is an
- `MANTISSA_MASK`: Bitmask to extract the mantissa (significant digits), excluding
- `CARRY_MASK`: Mask to determine if a full-carry occurred (1 in bit above hidden bit).
- `INFINITY_BITS`: Positive infinity as bits.
- `NEGATIVE_INFINITY_BITS`: Positive infinity as bits.
- `EXPONENT_SIZE`: The number of bits in the exponent.
- `MANTISSA_SIZE`: Size of the significand (mantissa) without the hidden bit.
- `EXPONENT_BIAS`: Bias of the exponent. See [`exponent bias`].
- `DENORMAL_EXPONENT`: Exponent portion of a [`denormal`] float.
- `MAX_EXPONENT`: Maximum (unbiased) exponent value in the float.
- `to_bits`: Raw transmutation to the unsigned integral type.
- `from_bits`: Raw transmutation from the unsigned integral type.
- `ln`: Returns the natural logarithm of the number.
- `floor`: Returns the largest integer less than or equal to `self`.
- `is_sign_positive`: Returns true if `self` has a positive sign, including `+0.0`,
- `is_sign_negative`: Returns true if `self` has a negative sign, including `-0.0`,
- `is_denormal`: Returns true if the float is [`denormal`].
- `is_special`: Returns true if the float is NaN, positive infinity, or negative
- `is_nan`: Returns true if the float is NaN.
- `is_inf`: Returns true if the float is positive or negative infinity.
- `is_odd`: Returns true if the float's least-significant mantissa bit is odd.
- `is_even`: Returns true if the float's least-significant mantissa bit is even.
- `needs_negative_sign`: Returns true if the float needs a negative sign when serializing it.
- `exponent`: Get the unbiased exponent component from the float.
- `mantissa`: Get the mantissa (significand) component from float.
- `next`: Get next greater float.
- `next_positive`: Get next greater float for a positive float.
- `prev`: Get previous greater float, such that `self.prev().next() == self`.
- `prev_positive`: Get previous greater float for a positive float.
- `round_positive_even`: Round a positive number to even.
- `max_finite`: Get the max of two finite numbers.
- `min_finite`: Get the min of two finite numbers.



## lexical_util::num::Integer

*Trait*

The base trait for all signed and unsigned [`integers`].

[`integers`]: https://en.wikipedia.org/wiki/Integer_(computer_science)

**Methods:**

- `ZERO`: A value equal to `0`.
- `ONE`: A value equal to `1`.
- `TWO`: A value equal to `2`.
- `MAX`: The largest value that can be represented by this integer type.
- `MIN`: The smallest value that can be represented by this integer type.
- `BITS`: The size of this integer type in bits.
- `leading_zeros`: Returns the number of leading zeros in the binary representation
- `trailing_zeros`: Returns the number of trailing zeros in the binary representation
- `pow`: Raises self to the power of `exp`, using exponentiation by squaring.
- `checked_pow`: Checked exponentiation. Computes `self.pow(exp)`, returning
- `overflowing_pow`: Raises self to the power of `exp`, using exponentiation by squaring.
- `checked_add`: Checked integer addition. Computes `self + i`, returning `None` if
- `checked_sub`: Checked integer subtraction. Computes `self - i`, returning `None`
- `checked_mul`: Checked integer multiplication. Computes `self * rhs`, returning `None`
- `overflowing_add`: Calculates `self + i`.
- `overflowing_sub`: Calculates `self - i`.
- `overflowing_mul`: Calculates `self * i`.
- `wrapping_add`: Wrapping (modular) addition. Computes `self + i`, wrapping around at
- `wrapping_sub`: Wrapping (modular) subtraction. Computes `self - i`, wrapping around at
- `wrapping_mul`: Wrapping (modular) multiplication. Computes `self * i`, wrapping around at
- `wrapping_neg`: Wrapping (modular) negation. Computes `-self`, wrapping around at
- `saturating_add`: Saturating integer addition. Computes `self + i`, saturating at the
- `saturating_sub`: Saturating integer subtraction. Computes `self - i`, saturating at the
- `saturating_mul`: Saturating integer multiplication. Computes `self * i`, saturating at
- `ceil_divmod`: Get the fast ceiling of the quotient from integer division.
- `ceil_div`: Get the fast ceiling of the quotient from integer division.
- `ceil_mod`: Get the fast ceiling modulus from integer division.
- `bit_length`: Get the number of bits in a value.
- `is_odd`: Returns true if the least-significant bit is odd.
- `is_even`: Returns true if the least-significant bit is even.
- `overflow_digits`: Get the maximum number of digits before the slice will overflow.



## lexical_util::num::Number

*Trait*

The base trait for all numbers (integers and floating-point numbers).

**Methods:**

- `IS_SIGNED`: If the number can hold negative values.



## lexical_util::num::Primitive

*Trait*

The base trait for all [`primitive`] types.

[`primitive`]: https://doc.rust-lang.org/rust-by-example/primitives.html



## lexical_util::num::SignedInteger

*Trait*

The trait for types that support [`signed`] integral operations, that is,
they can hold negative numbers.

[`signed`]: https://en.wikipedia.org/wiki/Integer_(computer_science)#Value_and_representation



## lexical_util::num::UnsignedInteger

*Trait*

The trait for types that support [`unsigned`] integral operations, that is,
they can only hold positive numbers.

[`unsigned`]: https://en.wikipedia.org/wiki/Integer_(computer_science)#Value_and_representation



## lexical_util::num::as_cast

*Function*

Allows the high-level conversion of generic types as if `as` was used.

# Examples

```rust
use lexical_util::num::as_cast;

assert_eq!(as_cast::<u8, u16>(256u16), 256u16 as u8); // 0
```

```rust
fn as_cast<U, T>(t: T) -> U
```



