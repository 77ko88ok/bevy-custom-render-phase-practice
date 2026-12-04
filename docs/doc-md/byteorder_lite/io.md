**byteorder_lite > io**

# Module: io

## Contents

**Traits**

- [`ReadBytesExt`](#readbytesext) - Extends [`Read`] with methods for reading numbers. (For `std::io`.)
- [`WriteBytesExt`](#writebytesext) - Extends [`Write`] with methods for writing numbers. (For `std::io`.)

---

## byteorder_lite::io::ReadBytesExt

*Trait*

Extends [`Read`] with methods for reading numbers. (For `std::io`.)

Most of the methods defined here have an unconstrained type parameter that
must be explicitly instantiated. Typically, it is instantiated with either
the [`BigEndian`] or [`LittleEndian`] types defined in this crate.

# Examples

Read unsigned 16 bit big-endian integers from a [`Read`]:

```rust
use std::io::Cursor;
use byteorder_lite::{BigEndian, ReadBytesExt};

let mut rdr = Cursor::new(vec![2, 5, 3, 0]);
assert_eq!(517, rdr.read_u16::<BigEndian>().unwrap());
assert_eq!(768, rdr.read_u16::<BigEndian>().unwrap());
```

[`BigEndian`]: enum.BigEndian.html
[`LittleEndian`]: enum.LittleEndian.html
[`Read`]: https://doc.rust-lang.org/std/io/trait.Read.html

**Methods:**

- `read_u8`: Reads an unsigned 8 bit integer from the underlying reader.
- `read_i8`: Reads a signed 8 bit integer from the underlying reader.
- `read_u16`: Reads an unsigned 16 bit integer from the underlying reader.
- `read_i16`: Reads a signed 16 bit integer from the underlying reader.
- `read_u24`: Reads an unsigned 24 bit integer from the underlying reader.
- `read_i24`: Reads a signed 24 bit integer from the underlying reader.
- `read_u32`: Reads an unsigned 32 bit integer from the underlying reader.
- `read_i32`: Reads a signed 32 bit integer from the underlying reader.
- `read_u48`: Reads an unsigned 48 bit integer from the underlying reader.
- `read_i48`: Reads a signed 48 bit integer from the underlying reader.
- `read_u64`: Reads an unsigned 64 bit integer from the underlying reader.
- `read_i64`: Reads a signed 64 bit integer from the underlying reader.
- `read_u128`: Reads an unsigned 128 bit integer from the underlying reader.
- `read_i128`: Reads a signed 128 bit integer from the underlying reader.
- `read_uint`: Reads an unsigned n-bytes integer from the underlying reader.
- `read_int`: Reads a signed n-bytes integer from the underlying reader.
- `read_uint128`: Reads an unsigned n-bytes integer from the underlying reader.
- `read_int128`: Reads a signed n-bytes integer from the underlying reader.
- `read_f32`: Reads a IEEE754 single-precision (4 bytes) floating point number from
- `read_f64`: Reads a IEEE754 double-precision (8 bytes) floating point number from



## byteorder_lite::io::WriteBytesExt

*Trait*

Extends [`Write`] with methods for writing numbers. (For `std::io`.)

Most of the methods defined here have an unconstrained type parameter that
must be explicitly instantiated. Typically, it is instantiated with either
the [`BigEndian`] or [`LittleEndian`] types defined in this crate.

# Examples

Write unsigned 16 bit big-endian integers to a [`Write`]:

```rust
use byteorder_lite::{BigEndian, WriteBytesExt};

let mut wtr = vec![];
wtr.write_u16::<BigEndian>(517).unwrap();
wtr.write_u16::<BigEndian>(768).unwrap();
assert_eq!(wtr, vec![2, 5, 3, 0]);
```

[`BigEndian`]: enum.BigEndian.html
[`LittleEndian`]: enum.LittleEndian.html
[`Write`]: https://doc.rust-lang.org/std/io/trait.Write.html

**Methods:**

- `write_u8`: Writes an unsigned 8 bit integer to the underlying writer.
- `write_i8`: Writes a signed 8 bit integer to the underlying writer.
- `write_u16`: Writes an unsigned 16 bit integer to the underlying writer.
- `write_i16`: Writes a signed 16 bit integer to the underlying writer.
- `write_u24`: Writes an unsigned 24 bit integer to the underlying writer.
- `write_i24`: Writes a signed 24 bit integer to the underlying writer.
- `write_u32`: Writes an unsigned 32 bit integer to the underlying writer.
- `write_i32`: Writes a signed 32 bit integer to the underlying writer.
- `write_u48`: Writes an unsigned 48 bit integer to the underlying writer.
- `write_i48`: Writes a signed 48 bit integer to the underlying writer.
- `write_u64`: Writes an unsigned 64 bit integer to the underlying writer.
- `write_i64`: Writes a signed 64 bit integer to the underlying writer.
- `write_u128`: Writes an unsigned 128 bit integer to the underlying writer.
- `write_i128`: Writes a signed 128 bit integer to the underlying writer.
- `write_uint`: Writes an unsigned n-bytes integer to the underlying writer.
- `write_int`: Writes a signed n-bytes integer to the underlying writer.
- `write_uint128`: Writes an unsigned n-bytes integer to the underlying writer.
- `write_int128`: Writes a signed n-bytes integer to the underlying writer.
- `write_f32`: Writes a IEEE754 single-precision (4 bytes) floating point number to
- `write_f64`: Writes a IEEE754 double-precision (8 bytes) floating point number to



