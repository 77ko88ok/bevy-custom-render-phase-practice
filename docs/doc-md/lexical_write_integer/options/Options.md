**lexical_write_integer > options > Options**

# Module: options::Options

## Contents

**Functions**

- [`buffer_size_const`](#buffer_size_const) - Get an upper bound on the required buffer size.

---

## lexical_write_integer::options::Options::buffer_size_const

*Function*

Get an upper bound on the required buffer size.

This is always [`FORMATTED_SIZE`][FormattedSize::FORMATTED_SIZE]
or [`FORMATTED_SIZE_DECIMAL`][FormattedSize::FORMATTED_SIZE_DECIMAL],
depending on the radix.

```rust
fn buffer_size_const<T, const FORMAT>(self: &Self) -> usize
```



