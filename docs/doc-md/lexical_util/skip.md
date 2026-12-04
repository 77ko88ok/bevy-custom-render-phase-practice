**lexical_util > skip**

# Module: skip

## Contents

**Structs**

- [`Bytes`](#bytes) - Slice iterator that skips characters matching a given value.
- [`ExponentDigitsIterator`](#exponentdigitsiterator) - Iterator that skips over digit separators in the exponent.
- [`FractionDigitsIterator`](#fractiondigitsiterator) - Iterator that skips over digit separators in the fraction.
- [`IntegerDigitsIterator`](#integerdigitsiterator) - Iterator that skips over digit separators in the integer.
- [`SpecialDigitsIterator`](#specialdigitsiterator) - Iterator that skips over digit separators in special floats.

**Traits**

- [`AsBytes`](#asbytes) - Trait to simplify creation of a `Bytes` object.

---

## lexical_util::skip::AsBytes

*Trait*

Trait to simplify creation of a `Bytes` object.

**Methods:**

- `bytes`: Create `Bytes` from object.



## lexical_util::skip::Bytes

*Struct*

Slice iterator that skips characters matching a given value.

This wraps an iterator over a contiguous block of memory,
and only returns values that are not equal to skip.

The format allows us to dictate the actual behavior of
the iterator: in what contexts does it skip digit separators.

`FORMAT` is required to tell us what the digit separator is, and where
the digit separators are allowed, as well tell us the radix.
The radix is required to allow us to differentiate digit from
non-digit characters (see [`DigitSeparators`](/docs/DigitSeparators.md)
for a detailed explanation on why).

**Generic Parameters:**
- 'a
- const FORMAT

**Methods:**

- `fn new(slc: &'a [u8]) -> Self` - Create new byte object.
- `fn integer_iter<'b>(self: &'b  mut Self) -> IntegerDigitsIterator<'a, 'b, FORMAT>` - Get iterator over integer digits.
- `fn fraction_iter<'b>(self: &'b  mut Self) -> FractionDigitsIterator<'a, 'b, FORMAT>` - Get iterator over fraction digits.
- `fn exponent_iter<'b>(self: &'b  mut Self) -> ExponentDigitsIterator<'a, 'b, FORMAT>` - Get iterator over exponent digits.
- `fn special_iter<'b>(self: &'b  mut Self) -> SpecialDigitsIterator<'a, 'b, FORMAT>` - Get iterator over special floating point values.

**Trait Implementations:**

- **Iter**
  - `fn get_buffer(self: &Self) -> &'a [u8]`
  - `fn cursor(self: &Self) -> usize` - Get the current index of the iterator in the slice.
  - `fn set_cursor(self: & mut Self, index: usize)` - Set the current index of the iterator in the slice.
  - `fn current_count(self: &Self) -> usize` - Get the current number of digits returned by the iterator.
  - `fn step_by_unchecked(self: & mut Self, count: usize)`
  - `fn peek_many_unchecked<V>(self: &Self) -> V`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## lexical_util::skip::ExponentDigitsIterator

*Struct*

Iterator that skips over digit separators in the exponent.

**Generic Parameters:**
- 'a
- 'b
- const FORMAT



## lexical_util::skip::FractionDigitsIterator

*Struct*

Iterator that skips over digit separators in the fraction.

**Generic Parameters:**
- 'a
- 'b
- const FORMAT



## lexical_util::skip::IntegerDigitsIterator

*Struct*

Iterator that skips over digit separators in the integer.

**Generic Parameters:**
- 'a
- 'b
- const FORMAT



## lexical_util::skip::SpecialDigitsIterator

*Struct*

Iterator that skips over digit separators in special floats.

**Generic Parameters:**
- 'a
- 'b
- const FORMAT



