**writeable > cmp**

# Module: cmp

## Contents

**Functions**

- [`cmp_str`](#cmp_str) - Compares the contents of a `Writeable` to the given bytes
- [`cmp_utf8`](#cmp_utf8) - Compares the contents of a [`Writeable`] to the given UTF-8 bytes without allocating memory.

---

## writeable::cmp::cmp_str

*Function*

Compares the contents of a `Writeable` to the given bytes
without allocating a String to hold the `Writeable` contents.

This returns a lexicographical comparison, the same as if the Writeable
were first converted to a String and then compared with `Ord`. For a
string ordering suitable for display to end users, use a localized
collation crate, such as `icu_collator`.

# Examples

```
use core::cmp::Ordering;
use core::fmt;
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
let message_str = message.write_to_string();

assert_eq!(Ordering::Equal, writeable::cmp_str(&message, "Hello, Alice!"));

assert_eq!(Ordering::Greater, writeable::cmp_str(&message, "Alice!"));
assert_eq!(Ordering::Greater, (*message_str).cmp("Alice!"));

assert_eq!(Ordering::Less, writeable::cmp_str(&message, "Hello, Bob!"));
assert_eq!(Ordering::Less, (*message_str).cmp("Hello, Bob!"));
```

This function can be combined with `writeable::concat_writeable!` to make an efficient
comparison between a string and a sequence of substrings:

```
use core::cmp::Ordering;

assert_eq!(
    Ordering::Less,
    writeable::cmp_str(&writeable::concat_writeable!("loop", 1), "loop12")
);
assert_eq!(
    Ordering::Equal,
    writeable::cmp_str(&writeable::concat_writeable!("loop", 12), "loop12")
);
assert_eq!(
    Ordering::Greater,
    writeable::cmp_str(&writeable::concat_writeable!("loop", 2), "loop12")
);
```

```rust
fn cmp_str<impl Writeable>(writeable: &impl Trait, other: &str) -> core::cmp::Ordering
```



## writeable::cmp::cmp_utf8

*Function*

Compares the contents of a [`Writeable`] to the given UTF-8 bytes without allocating memory.

For more details, see: [`cmp_str`]

```rust
fn cmp_utf8<impl Writeable>(writeable: &impl Trait, other: &[u8]) -> core::cmp::Ordering
```



