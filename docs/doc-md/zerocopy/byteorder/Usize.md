**zerocopy > byteorder > Usize**

# Module: byteorder::Usize

## Contents

**Functions**

- [`get`](#get) - Returns the value as a primitive type, possibly performing
- [`new`](#new) - Constructs a new value, possibly performing an endianness
- [`set`](#set) - Updates the value in place as a primitive type, possibly

---

## zerocopy::byteorder::Usize::get

*Function*

Returns the value as a primitive type, possibly performing
an endianness swap to guarantee that the return value has
the endianness of the native platform.

```rust
fn get(self: Self) -> usize
```



## zerocopy::byteorder::Usize::new

*Function*

Constructs a new value, possibly performing an endianness
swap to guarantee that the returned value has endianness
`O`.

```rust
fn new(n: usize) -> Usize<O>
```



## zerocopy::byteorder::Usize::set

*Function*

Updates the value in place as a primitive type, possibly
performing an endianness swap to guarantee that the stored value
has the endianness `O`.

```rust
fn set(self: & mut Self, n: usize)
```



