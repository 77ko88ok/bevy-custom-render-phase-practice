**base64 > write > encoder**

# Module: write::encoder

## Contents

**Structs**

- [`EncoderWriter`](#encoderwriter) - A `Write` implementation that base64 encodes data before delegating to the wrapped writer.

---

## base64::write::encoder::EncoderWriter

*Struct*

A `Write` implementation that base64 encodes data before delegating to the wrapped writer.

Because base64 has special handling for the end of the input data (padding, etc), there's a
`finish()` method on this type that encodes any leftover input bytes and adds padding if
appropriate. It's called automatically when deallocated (see the `Drop` implementation), but
any error that occurs when invoking the underlying writer will be suppressed. If you want to
handle such errors, call `finish()` yourself.

# Examples

```
use std::io::Write;
use base64::engine::general_purpose;

// use a vec as the simplest possible `Write` -- in real code this is probably a file, etc.
let mut enc = base64::write::EncoderWriter::new(Vec::new(), &general_purpose::STANDARD);

// handle errors as you normally would
enc.write_all(b"asdf").unwrap();

// could leave this out to be called by Drop, if you don't care
// about handling errors or getting the delegate writer back
let delegate = enc.finish().unwrap();

// base64 was written to the writer
assert_eq!(b"YXNkZg==", &delegate[..]);

```

# Panics

Calling `write()` (or related methods) or `finish()` after `finish()` has completed without
error is invalid and will panic.

# Errors

Base64 encoding itself does not generate errors, but errors from the wrapped writer will be
returned as per the contract of `Write`.

# Performance

It has some minor performance loss compared to encoding slices (a couple percent).
It does not do any heap allocation.

# Limitations

Owing to the specification of the `write` and `flush` methods on the `Write` trait and their
implications for a buffering implementation, these methods may not behave as expected. In
particular, calling `write_all` on this interface may fail with `io::ErrorKind::WriteZero`.
See the documentation of the `Write` trait implementation for further details.

**Generic Parameters:**
- 'e
- E
- W

**Methods:**

- `fn new(delegate: W, engine: &'e E) -> EncoderWriter<'e, E, W>` - Create a new encoder that will write to the provided delegate writer.
- `fn finish(self: & mut Self) -> Result<W>` - Encode all remaining buffered data and write it, including any trailing incomplete input
- `fn into_inner(self: Self) -> W` - Unwraps this `EncoderWriter`, returning the base writer it writes base64 encoded output

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Write**
  - `fn write(self: & mut Self, input: &[u8]) -> Result<usize>` - Encode input and then write to the delegate writer.
  - `fn flush(self: & mut Self) -> Result<()>` - Because this is usually treated as OK to call multiple times, it will *not* flush any
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



