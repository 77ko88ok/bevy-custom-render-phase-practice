# arrayvec

**arrayvec** provides the types [`ArrayVec`] and [`ArrayString`]: 
array-backed vector and string types, which store their contents inline.

The arrayvec package has the following cargo features:

- `std`
  - Optional, enabled by default
  - Use libstd; disable to use `no_std` instead.

- `serde`
  - Optional
  - Enable serialization for ArrayVec and ArrayString using serde 1.x

- `zeroize`
  - Optional
  - Implement `Zeroize` for ArrayVec and ArrayString

## Rust Version

This version of arrayvec requires Rust 1.51 or later.


## Modules

### [`array_string`](array_string.md)

*1 struct*

### [`arrayvec`](arrayvec.md)

*3 structs*

### [`arrayvec::ArrayVec`](arrayvec/ArrayVec.md)

*1 function*

### [`errors`](errors.md)

*1 struct*

