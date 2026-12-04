**base64 > read > decoder**

# Module: read::decoder

## Contents

**Structs**

- [`DecoderReader`](#decoderreader) - A `Read` implementation that decodes base64 data read from an underlying reader.

---

## base64::read::decoder::DecoderReader

*Struct*

A `Read` implementation that decodes base64 data read from an underlying reader.

# Examples

```
use std::io::Read;
use std::io::Cursor;
use base64::engine::general_purpose;

// use a cursor as the simplest possible `Read` -- in real code this is probably a file, etc.
let mut wrapped_reader = Cursor::new(b"YXNkZg==");
let mut decoder = base64::read::DecoderReader::new(
    &mut wrapped_reader,
    &general_purpose::STANDARD);

// handle errors as you normally would
let mut result = Vec::new();
decoder.read_to_end(&mut result).unwrap();

assert_eq!(b"asdf", &result[..]);

```

**Generic Parameters:**
- 'e
- E
- R

**Methods:**

- `fn new(reader: R, engine: &'e E) -> Self` - Create a new decoder that will read from the provided reader `r`.
- `fn into_inner(self: Self) -> R` - Unwraps this `DecoderReader`, returning the base reader which it reads base64 encoded

**Trait Implementations:**

- **Read**
  - `fn read(self: & mut Self, buf: & mut [u8]) -> io::Result<usize>` - Decode input from the wrapped reader.
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



