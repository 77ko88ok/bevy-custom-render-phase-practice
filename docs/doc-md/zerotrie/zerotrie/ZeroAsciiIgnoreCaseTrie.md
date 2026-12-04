**zerotrie > zerotrie > ZeroAsciiIgnoreCaseTrie**

# Module: zerotrie::ZeroAsciiIgnoreCaseTrie

## Contents

**Functions**

- [`cursor`](#cursor) - Gets a cursor into the current trie.

---

## zerotrie::zerotrie::ZeroAsciiIgnoreCaseTrie::cursor

*Function*

Gets a cursor into the current trie.

Useful to query a trie with data that is not a slice.

This is currently supported only on [`ZeroTrieSimpleAscii`]
and [`ZeroAsciiIgnoreCaseTrie`].

# Examples

Get a value out of a trie by [writing](fmt::Write) it to the cursor:

```
use core::fmt::Write;
use zerotrie::ZeroAsciiIgnoreCaseTrie;

// A trie with two values: "aBc" and "aBcdEf"
let trie = ZeroAsciiIgnoreCaseTrie::from_bytes(b"aBc\x80dEf\x81");

// Get out the value for "abc" (case-insensitive!)
let mut cursor = trie.cursor();
write!(&mut cursor, "abc");
assert_eq!(cursor.take_value(), Some(0));
```

For more examples, see [`ZeroTrieSimpleAscii::cursor`].

```rust
fn cursor(self: &Self) -> ZeroAsciiIgnoreCaseTrieCursor
```



