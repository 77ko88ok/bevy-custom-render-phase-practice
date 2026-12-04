**lexical_util > iterator**

# Module: iterator

## Contents

**Traits**

- [`DigitsIter`](#digitsiter) - Iterator over a contiguous block of bytes.
- [`Iter`](#iter) - A trait for working with iterables of bytes.

---

## lexical_util::iterator::DigitsIter

*Trait*

Iterator over a contiguous block of bytes.

This allows us to convert to-and-from-slices, raw pointers, and
peek/query the data from either end cheaply.

A default implementation is provided for slice iterators.
This trait **should never** return `null` from `as_ptr`, or be
implemented for non-contiguous data.

**Methods:**

- `is_consumed`: Get if the iterator cannot return any more elements.
- `increment_count`: Increment the number of digits that have been returned by the iterator.
- `peek`: Peek the next value of the iterator, without consuming it.
- `try_read`: Peek the next value of the iterator, and step only if it exists.
- `peek_is_cased`: Check if the next element is a given value.
- `peek_is_uncased`: Check if the next element is a given value without case sensitivity.
- `peek_is`: Check if the next element is a given value with optional case
- `read_if`: Peek the next value and consume it if the read value matches the
- `read_if_value_cased`: Read a value if the value matches the provided one.
- `read_if_value_uncased`: Read a value if the value matches the provided one without case
- `read_if_value`: Read a value if the value matches the provided one.
- `skip_zeros`: Skip zeros from the start of the iterator
- `is_digit`: Determine if the character is a digit.



## lexical_util::iterator::Iter

*Trait*

A trait for working with iterables of bytes.

These iterators can either be contiguous or not contiguous and provide
methods for reading data and accessing underlying data. The readers
can either be contiguous or non-contiguous, although performance and
some API methods may not be available for both.

# Safety

Safe if [`set_cursor`] is set to an index <= [`buffer_length`], so no
out-of-bounds reads can occur. Also, [`get_buffer`] must return a slice of
initialized bytes. The caller must also ensure that any calls that increment
the cursor, such as [`step_by_unchecked`], [`step_unchecked`], and
[`peek_many_unchecked`] never exceed [`buffer_length`] as well.

[`set_cursor`]: `Iter::set_cursor`
[`buffer_length`]: `Iter::buffer_length`
[`get_buffer`]: `Iter::get_buffer`
[`step_by_unchecked`]: `Iter::step_by_unchecked`
[`step_unchecked`]: `Iter::step_unchecked`
[`peek_many_unchecked`]: `Iter::peek_many_unchecked`

**Methods:**

- `IS_CONTIGUOUS`: Determine if the buffer is contiguous in memory.
- `as_ptr`: Get a ptr to the current start of the buffer.
- `as_slice`: Get a slice to the current start of the buffer.
- `get_buffer`: Get a slice to the full underlying contiguous buffer,
- `buffer_length`: Get the total number of elements in the underlying buffer.
- `is_buffer_empty`: Get if no bytes are available in the buffer.
- `cursor`: Get the current index of the iterator in the slice.
- `set_cursor`: Set the current index of the iterator in the slice.
- `current_count`: Get the current number of digits returned by the iterator.
- `is_contiguous`: Determine if the buffer is contiguous.
- `first`: Get the next value available without consuming it.
- `first_is_cased`: Check if the next element is a given value.
- `first_is_uncased`: Check if the next element is a given value without case sensitivity.
- `first_is`: Check if the next item in buffer is a given value with optional case
- `step_by_unchecked`: Advance the internal slice by `N` elements.
- `step_unchecked`: Advance the internal slice by 1 element.
- `peek_many_unchecked`: Read a value of a difference type from the iterator.
- `peek_u32`: Try to read a the next four bytes as a u32.
- `peek_u64`: Try to read the next eight bytes as a u64.



