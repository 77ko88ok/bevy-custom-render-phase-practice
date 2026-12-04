**piper > Writer**

# Module: Writer

## Contents

**Functions**

- [`produced`](#produced) - Notify the pipe that `n` bytes have been written to the buffer returned by `write_buf()`.
- [`write_buf`](#write_buf) - Get a mutable slice of the pipe's internal buffer that can be written to.

---

## piper::Writer::produced

*Function*

Notify the pipe that `n` bytes have been written to the buffer returned by `write_buf()`.

## Panics
  * if `n` is greater than the size of the buffer returned by `write_buf()`.

```rust
fn produced(self: & mut Self, n: usize)
```



## piper::Writer::write_buf

*Function*

Get a mutable slice of the pipe's internal buffer that can be written to.

The contents of the slice are initialized but unspecified and you should
not read from it or assume its contents are zeroed.

The `max` parameter is an upper bound on the size of the slice returned,
limiting the number of bytes that will be initialized when using the
buffer for the first time.

After writing to the buffer, you should call [`produced(n)`] to notify the
pipe that `n` bytes have been written to the buffer and make them available
to the reader.

```rust
fn write_buf(self: & mut Self, max: usize) -> & mut [u8]
```



