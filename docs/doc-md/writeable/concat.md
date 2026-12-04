**writeable > concat**

# Module: concat

## Contents

**Structs**

- [`Concat`](#concat) - A [`Writeable`] that efficiently concatenates two other [`Writeable`]s.

---

## writeable::concat::Concat

*Struct*

A [`Writeable`] that efficiently concatenates two other [`Writeable`]s.

See the [`concat_writeable!`] macro for a convenient way to make one of these.

# Examples

```
use writeable::adapters::Concat;
use writeable::assert_writeable_eq;

assert_writeable_eq!(Concat("Number: ", 25), "Number: 25");
```

With [`TryWriteable`]:

```
use writeable::adapters::Concat;
use writeable::assert_try_writeable_eq;
use writeable::TryWriteable;

struct AlwaysPanic;

impl TryWriteable for AlwaysPanic {
    type Error = &'static str;
    fn try_write_to_parts<W: writeable::PartsWrite + ?Sized>(
        &self,
        _sink: &mut W,
    ) -> Result<Result<(), Self::Error>, core::fmt::Error> {
        // Unreachable panic: the first Writeable errors,
        // so the second Writeable is not evaluated.
        panic!("this is a test to demonstrate unreachable code")
    }
}

let writeable0: Result<&str, &str> = Err("error message");
let writeable1 = AlwaysPanic;

assert_try_writeable_eq!(
    Concat(writeable0, writeable1),
    "error message",
    Err("error message"),
)
```

**Generic Parameters:**
- A
- B

**Tuple Struct**: `(A, B)`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **TryWriteable**
  - `fn try_write_to<W>(self: &Self, sink: & mut W) -> Result<Result<(), <Self as >::Error>, fmt::Error>`
  - `fn try_write_to_parts<S>(self: &Self, sink: & mut S) -> Result<Result<(), <Self as >::Error>, fmt::Error>`
  - `fn writeable_length_hint(self: &Self) -> crate::LengthHint`
- **Writeable**
  - `fn write_to<W>(self: &Self, sink: & mut W) -> fmt::Result`
  - `fn write_to_parts<S>(self: &Self, sink: & mut S) -> fmt::Result`
  - `fn writeable_length_hint(self: &Self) -> crate::LengthHint`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



