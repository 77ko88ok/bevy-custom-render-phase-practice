**writeable > to_string_or_borrow**

# Module: to_string_or_borrow

## Contents

**Functions**

- [`to_string_or_borrow`](#to_string_or_borrow) - Writes the contents of a `Writeable` to a string, returning a reference

---

## writeable::to_string_or_borrow::to_string_or_borrow

*Function*

Writes the contents of a `Writeable` to a string, returning a reference
to a slice if it matches the provided reference bytes, and allocating a
String otherwise.

This function is useful if you have borrowed bytes which you expect
to be equal to a writeable a high percentage of the time.

You can also use this function to make a more efficient implementation of
[`Writeable::write_to_string`].

# Examples

Basic usage and behavior:

```
use std::fmt;
use std::borrow::Cow;
use writeable::Writeable;

struct WelcomeMessage<'s> {
    pub name: &'s str,
}

impl<'s> Writeable for WelcomeMessage<'s> {
    // see impl in Writeable docs
#    fn write_to<W: fmt::Write + ?Sized>(&self, sink: &mut W) -> fmt::Result {
#        sink.write_str("Hello, ")?;
#        sink.write_str(self.name)?;
#        sink.write_char('!')?;
#        Ok(())
#    }
}

let message = WelcomeMessage { name: "Alice" };

assert!(matches!(
    writeable::to_string_or_borrow(&message, b""),
    Cow::Owned(s) if s == "Hello, Alice!"
));
assert!(matches!(
    writeable::to_string_or_borrow(&message, b"Hello"),
    Cow::Owned(s) if s == "Hello, Alice!"
));
assert!(matches!(
    writeable::to_string_or_borrow(&message, b"Hello, Bob!"),
    Cow::Owned(s) if s == "Hello, Alice!"
));
assert!(matches!(
    writeable::to_string_or_borrow(&message, b"Hello, Alice!"),
    Cow::Borrowed("Hello, Alice!")
));

// Borrowing can use a prefix:
assert!(matches!(
    writeable::to_string_or_borrow(&message, b"Hello, Alice!..\xFF\x00\xFF"),
    Cow::Borrowed("Hello, Alice!")
));
```

Example use case: a function that transforms a string to lowercase.
We are also able to write a more efficient implementation of
[`Writeable::write_to_string`] in this situation.

```
use std::fmt;
use std::borrow::Cow;
use writeable::Writeable;

struct MakeAsciiLower<'a>(&'a str);

impl<'a> Writeable for MakeAsciiLower<'a> {
    fn write_to<W: fmt::Write + ?Sized>(&self, sink: &mut W) -> fmt::Result {
        for c in self.0.chars() {
            sink.write_char(c.to_ascii_lowercase())?;
        }
        Ok(())
    }
    #[inline]
    fn writeable_borrow(&self) -> Option<&str> {
        self.0.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_whitespace()).then_some(self.0)
    }
}

fn make_lowercase(input: &str) -> Cow<'_, str> {
    let writeable = MakeAsciiLower(input);
    writeable::to_string_or_borrow(&writeable, input.as_bytes())
}

assert!(matches!(
    make_lowercase("this is lowercase"),
    Cow::Borrowed("this is lowercase")
));
assert!(matches!(
    make_lowercase("this is UPPERCASE"),
    Cow::Owned(s) if s == "this is uppercase"
));

assert!(matches!(
    MakeAsciiLower("this is lowercase").write_to_string(),
    Cow::Borrowed("this is lowercase")
));
assert!(matches!(
    MakeAsciiLower("this is UPPERCASE").write_to_string(),
    Cow::Owned(s) if s == "this is uppercase"
));
```

```rust
fn to_string_or_borrow<'a, impl Writeable>(writeable: &impl Trait, reference_bytes: &'a [u8]) -> alloc::borrow::Cow<'a, str>
```



