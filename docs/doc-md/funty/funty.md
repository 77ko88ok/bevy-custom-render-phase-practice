**funty**

# Module: funty

## Contents

**Traits**

- [`AtLeast128`](#atleast128) - Declare that a type is one hundred twenty-eight or more bits wide.
- [`AtLeast16`](#atleast16) - Declare that a type is sixteen or more bits wide.
- [`AtLeast32`](#atleast32) - Declare that a type is thirty-two or more bits wide.
- [`AtLeast64`](#atleast64) - Declare that a type is sixty-four or more bits wide.
- [`AtLeast8`](#atleast8) - Declare that a type is eight or more bits wide.
- [`AtMost128`](#atmost128) - Declare that a type is one hundred twenty-eight or fewer bits wide.
- [`AtMost16`](#atmost16) - Declare that a type is sixteen or fewer bits wide.
- [`AtMost32`](#atmost32) - Declare that a type is thirty-two or fewer bits wide.
- [`AtMost64`](#atmost64) - Declare that a type is sixty-four or fewer bits wide.
- [`AtMost8`](#atmost8) - Declare that a type is eight or fewer bits wide.
- [`Floating`](#floating) - Declare that a type is a floating-point number.
- [`Fundamental`](#fundamental) - Declare that a type is one of the language fundamental types.
- [`Integral`](#integral) - Declare that a type is a fixed-point integer.
- [`Is128`](#is128) - Declare that a type is exactly one hundred twenty-eight bits wide.
- [`Is16`](#is16) - Declare that a type is exactly sixteen bits wide.
- [`Is32`](#is32) - Declare that a type is exactly thirty-two bits wide.
- [`Is64`](#is64) - Declare that a type is exactly sixty-four bits wide.
- [`Is8`](#is8) - Declare that a type is exactly eight bits wide.
- [`Numeric`](#numeric) - Declare that a type is an abstract number.
- [`Signed`](#signed) - Declare that a type is a signed integer.
- [`Unsigned`](#unsigned) - Declare that a type is an unsigned integer.

---

## funty::AtLeast128

*Trait*

Declare that a type is one hundred twenty-eight or more bits wide.



## funty::AtLeast16

*Trait*

Declare that a type is sixteen or more bits wide.



## funty::AtLeast32

*Trait*

Declare that a type is thirty-two or more bits wide.



## funty::AtLeast64

*Trait*

Declare that a type is sixty-four or more bits wide.



## funty::AtLeast8

*Trait*

Declare that a type is eight or more bits wide.



## funty::AtMost128

*Trait*

Declare that a type is one hundred twenty-eight or fewer bits wide.



## funty::AtMost16

*Trait*

Declare that a type is sixteen or fewer bits wide.



## funty::AtMost32

*Trait*

Declare that a type is thirty-two or fewer bits wide.



## funty::AtMost64

*Trait*

Declare that a type is sixty-four or fewer bits wide.



## funty::AtMost8

*Trait*

Declare that a type is eight or fewer bits wide.



## funty::Floating

*Trait*

Declare that a type is a floating-point number.

**Methods:**

- `Raw`: The unsigned integer type of the same width as `Self`.
- `RADIX`: The radix or base of the internal representation of `f32`.
- `MANTISSA_DIGITS`: Number of significant digits in base 2.
- `DIGITS`: Approximate number of significant digits in base 10.
- `EPSILON`: [Machine epsilon] value for `f32`.
- `MIN`: Smallest finite `f32` value.
- `MIN_POSITIVE`: Smallest positive normal `f32` value.
- `MAX`: Largest finite `f32` value.
- `MIN_EXP`: One greater than the minimum possible normal power of 2 exponent.
- `MAX_EXP`: Maximum possible power of 2 exponent.
- `MIN_10_EXP`: Minimum possible normal power of 10 exponent.
- `MAX_10_EXP`: Maximum possible power of 10 exponent.
- `NAN`: Not a Number (NaN).
- `INFINITY`: Infinity (∞).
- `NEG_INFINITY`: Negative infinity (−∞).
- `PI`: Archimedes' constant (π)
- `FRAC_PI_2`: π/2
- `FRAC_PI_3`: π/3
- `FRAC_PI_4`: π/4
- `FRAC_PI_6`: π/6
- `FRAC_PI_8`: π/8
- `FRAC_1_PI`: 1/π
- `FRAC_2_PI`: 2/π
- `FRAC_2_SQRT_PI`: 2/sqrt(π)
- `SQRT_2`: sqrt(2)
- `FRAC_1_SQRT_2`: 1/sqrt(2)
- `E`: Euler’s number (e)
- `LOG2_E`: log<sub>2</sub>(e)
- `LOG10_E`: log<sub>10</sub>(e)
- `LN_2`: ln(2)
- `LN_10`: ln(10)
- `is_nan`: Returns `true` if this value is `NaN`.
- `is_infinite`: Returns `true` if this value is positive infinity or negative infinity,
- `is_finite`: Returns `true` if this number is neither infinite nor `NaN`.
- `is_normal`: Returns `true` if the number is neither zero, infinite, [subnormal], or
- `classify`: Returns the floating point category of the number. If only one property
- `is_sign_positive`: Returns `true` if `self` has a positive sign, including `+0.0`, `NaN`s
- `is_sign_negative`: Returns `true` if `self` has a negative sign, including `-0.0`, `NaN`s
- `recip`: Takes the reciprocal (inverse) of a number, `1/x`.
- `to_degrees`: Converts radians to degrees.
- `to_radians`: Converts degrees to radians.
- `max`: Returns the maximum of the two numbers.
- `min`: Returns the minimum of the two numbers.
- `to_bits`: Raw transmutation to `u32`.
- `from_bits`: Raw transmutation from `u32`.



## funty::Fundamental

*Trait*

Declare that a type is one of the language fundamental types.

**Methods:**

- `as_bool`: Tests `self != 0`.
- `as_char`: Represents `self` as a Unicode Scalar Value, if possible.
- `as_i8`: Performs `self as i8`.
- `as_i16`: Performs `self as i16`.
- `as_i32`: Performs `self as i32`.
- `as_i64`: Performs `self as i64`.
- `as_i128`: Performs `self as i128`.
- `as_isize`: Performs `self as isize`.
- `as_u8`: Performs `self as u8`.
- `as_u16`: Performs `self as u16`.
- `as_u32`: Performs `self as u32`.
- `as_u64`: Performs `self as u64`.
- `as_u128`: Performs `self as u128`.
- `as_usize`: Performs `self as usize`.
- `as_f32`: Performs `self as f32`.
- `as_f64`: Performs `self as f64`.



## funty::Integral

*Trait*

Declare that a type is a fixed-point integer.

This unifies all of the signed and unsigned integral types.

**Methods:**

- `ZERO`: The type’s zero value.
- `ONE`: The type’s step value.
- `MIN`: The type’s minimum value. This is zero for unsigned integers.
- `MAX`: The type’s maximum value.
- `BITS`: The size of this type in bits.
- `min_value`: Returns the smallest value that can be represented by this integer type.
- `max_value`: Returns the largest value that can be represented by this integer type.
- `from_str_radix`: Converts a string slice in a given base to an integer.
- `count_ones`: Returns the number of ones in the binary representation of `self`.
- `count_zeros`: Returns the number of zeros in the binary representation of `self`.
- `leading_zeros`: Returns the number of leading zeros in the binary representation of
- `trailing_zeros`: Returns the number of trailing zeros in the binary representation of
- `leading_ones`: Returns the number of leading ones in the binary representation of
- `trailing_ones`: Returns the number of trailing ones in the binary representation of
- `rotate_left`: Shifts the bits to the left by a specified amount, `n`, wrapping the
- `rotate_right`: Shifts the bits to the right by a specified amount, `n`, wrapping the
- `swap_bytes`: Reverses the byte order of the integer.
- `reverse_bits`: Reverses the bit pattern of the integer.
- `from_be`: Converts an integer from big endian to the target’s endianness.
- `from_le`: Converts an integer frm little endian to the target’s endianness.
- `to_be`: Converts `self` to big endian from the target’s endianness.
- `to_le`: Converts `self` to little endian from the target’s endianness.
- `checked_add`: Checked integer addition. Computes `self + rhs`, returning `None` if
- `checked_sub`: Checked integer subtraction. Computes `self - rhs`, returning `None` if
- `checked_mul`: Checked integer multiplication. Computes `self * rhs`, returning `None`
- `checked_div`: Checked integer division. Computes `self / rhs`, returning `None` if
- `checked_div_euclid`: Checked Euclidean division. Computes `self.div_euclid(rhs)`, returning
- `checked_rem`: Checked integer remainder. Computes `self % rhs`, returning `None` if
- `checked_rem_euclid`: Checked Euclidean remainder. Computes `self.rem_euclid(rhs)`, returning
- `checked_neg`: Checked negation. Computes `-self`, returning `None` if `self == MIN`.
- `checked_shl`: Checked shift left. Computes `self << rhs`, returning `None` if `rhs` is
- `checked_shr`: Checked shift right. Computes `self >> rhs`, returning `None` if `rhs`
- `checked_pow`: Checked exponentiation. Computes `self.pow(exp)`, returning `None` if
- `saturating_add`: Saturating integer addition. Computes `self + rhs`, saturating at the
- `saturating_sub`: Saturating integer subtraction. Computes `self - rhs`, saturating at the
- `saturating_mul`: Saturating integer multiplication. Computes `self * rhs`, saturating at
- `saturating_pow`: Saturating integer exponentiation. Computes `self.pow(exp)`, saturating
- `wrapping_add`: Wrapping (modular) addition. Computes `self + rhs`, wrapping around at
- `wrapping_sub`: Wrapping (modular) subtraction. Computes `self - rhs`, wrapping around
- `wrapping_mul`: Wrapping (modular) multiplication. Computes `self * rhs`, wrapping
- `wrapping_div`: Wrapping (modular) division. Computes `self / rhs`, wrapping around at
- `wrapping_div_euclid`: Wrapping Euclidean division. Computes `self.div_euclid(rhs)`, wrapping
- `wrapping_rem`: Wrapping (modular) remainder. Computes `self % rhs`, wrapping around at
- `wrapping_rem_euclid`: Wrapping Euclidean remainder. Computes `self.rem_euclid(rhs)`, wrapping
- `wrapping_neg`: Wrapping (modular) negation. Computes `-self`, wrapping around at the
- `wrapping_shl`: Panic-free bitwise shift-left; yields `self << mask(rhs)`, where `mask`
- `wrapping_shr`: Panic-free bitwise shift-right; yields `self >> mask(rhs)`, where `mask`
- `wrapping_pow`: Wrapping (modular) exponentiation. Computes `self.pow(exp)`, wrapping
- `overflowing_add`: Calculates `self + rhs`
- `overflowing_sub`: Calculates `self - rhs`
- `overflowing_mul`: Calculates the multiplication of `self` and `rhs`.
- `overflowing_div`: Calculates the divisor when `self` is divided by `rhs`.
- `overflowing_div_euclid`: Calculates the quotient of Euclidean division `self.div_euclid(rhs)`.
- `overflowing_rem`: Calculates the remainder when `self` is divided by `rhs`.
- `overflowing_rem_euclid`: Overflowing Euclidean remainder. Calculates `self.rem_euclid(rhs)`.
- `overflowing_neg`: Negates self, overflowing if this is equal to the minimum value.
- `overflowing_shl`: Shifts self left by `rhs` bits.
- `overflowing_shr`: Shifts self right by `rhs` bits.
- `overflowing_pow`: Raises self to the power of `exp`, using exponentiation by squaring.
- `pow`: Raises self to the power of `exp`, using exponentiation by squaring.
- `div_euclid`: Calculates the quotient of Euclidean division of self by rhs.
- `rem_euclid`: Calculates the least nonnegative remainder of `self (mod rhs)`.



## funty::Is128

*Trait*

Declare that a type is exactly one hundred twenty-eight bits wide.



## funty::Is16

*Trait*

Declare that a type is exactly sixteen bits wide.



## funty::Is32

*Trait*

Declare that a type is exactly thirty-two bits wide.



## funty::Is64

*Trait*

Declare that a type is exactly sixty-four bits wide.



## funty::Is8

*Trait*

Declare that a type is exactly eight bits wide.



## funty::Numeric

*Trait*

Declare that a type is an abstract number.

This unifies all of the signed-integer, unsigned-integer, and floating-point
types.

**Methods:**

- `Bytes`: The `[u8; N]` byte array that stores values of `Self`.
- `to_be_bytes`: Return the memory representation of this number as a byte array in
- `to_le_bytes`: Return the memory representation of this number as a byte array in
- `to_ne_bytes`: Return the memory representation of this number as a byte array in
- `from_be_bytes`: Create a numeric value from its representation as a byte array in big
- `from_le_bytes`: Create a numeric value from its representation as a byte array in little
- `from_ne_bytes`: Create a numeric value from its memory representation as a byte array in



## funty::Signed

*Trait*

Declare that a type is a signed integer.

**Methods:**

- `checked_abs`: Checked absolute value. Computes `self.abs()`, returning `None` if
- `wrapping_abs`: Wrapping (modular) absolute value. Computes `self.abs()`, wrapping
- `overflowing_abs`: Computes the absolute value of `self`.
- `abs`: 
- `signum`: Returns a number representing sign of `self`.
- `is_positive`: Returns `true` if `self` is positive and `false` if the number is zero
- `is_negative`: Returns `true` if `self` is negative and `false` if the number is zero



## funty::Unsigned

*Trait*

Declare that a type is an unsigned integer.

**Methods:**

- `is_power_of_two`: Returns `true` if and only if `self == 2^k` for some `k`.
- `next_power_of_two`: Returns the smallest power of two greater than or equal to `self`.
- `checked_next_power_of_two`: Returns the smallest power of two greater than or equal to `n`. If the



