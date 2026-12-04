**zerotrie > zerotrie > ZeroTrieSimpleAscii**

# Module: zerotrie::ZeroTrieSimpleAscii

## Contents

**Functions**

- [`cursor`](#cursor) - Gets a cursor into the current trie.
- [`from_sorted_str_tuples`](#from_sorted_str_tuples) - **Const Constructor:** Creates an [`ZeroTrieSimpleAscii`] from a sorted slice of keys and values.
- [`from_sorted_u8_tuples`](#from_sorted_u8_tuples) - **Const Constructor:** Creates an [`ZeroTrieSimpleAscii`] from a sorted slice of keys and values.

---

## zerotrie::zerotrie::ZeroTrieSimpleAscii::cursor

*Function*

Gets a cursor into the current trie.

Useful to query a trie with data that is not a slice.

This is currently supported only on [`ZeroTrieSimpleAscii`]
and [`ZeroAsciiIgnoreCaseTrie`].

# Examples

Get a value out of a trie by [writing](fmt::Write) it to the cursor:

```
use core::fmt::Write;
use zerotrie::ZeroTrieSimpleAscii;

// A trie with two values: "abc" and "abcdef"
let trie = ZeroTrieSimpleAscii::from_bytes(b"abc\x80def\x81");

// Get out the value for "abc"
let mut cursor = trie.cursor();
write!(&mut cursor, "abc");
assert_eq!(cursor.take_value(), Some(0));
```

Find the longest prefix match:

```
use zerotrie::ZeroTrieSimpleAscii;

// A trie with two values: "abc" and "abcdef"
let trie = ZeroTrieSimpleAscii::from_bytes(b"abc\x80def\x81");

// Find the longest prefix of the string "abcdxy":
let query = b"abcdxy";
let mut longest_prefix = 0;
let mut cursor = trie.cursor();
for (i, b) in query.iter().enumerate() {
    // Checking is_empty() is not required, but it is
    // good for efficiency
    if cursor.is_empty() {
        break;
    }
    if cursor.take_value().is_some() {
        longest_prefix = i;
    }
    cursor.step(*b);
}

// The longest prefix is "abc" which is length 3:
assert_eq!(longest_prefix, 3);
```

```rust
fn cursor(self: &Self) -> ZeroTrieSimpleAsciiCursor
```



## zerotrie::zerotrie::ZeroTrieSimpleAscii::from_sorted_str_tuples

*Function*

**Const Constructor:** Creates an [`ZeroTrieSimpleAscii`] from a sorted slice of keys and values.

This function needs to know the exact length of the resulting trie at compile time. To
figure out `N`, first set `N` to be too large (say 0xFFFF), then look at the resulting
compile error which will tell you how to set `N`, like this:

> the evaluated program panicked at 'Buffer too large. Size needed: 17'

That error message says you need to set `N` to 17.

Also see [`Self::from_sorted_u8_tuples`].

# Panics

Panics if `items` is not sorted, if `N` is not correct, or if any of the strings contain
non-ASCII characters.

# Examples

Create a `const` [`ZeroTrieSimpleAscii`](crate::ZeroTrieSimpleAscii) at compile time:

```
use zerotrie::ZeroTrieSimpleAscii;

// The required capacity for this trie happens to be 17 bytes
const TRIE: ZeroTrieSimpleAscii<[u8; 17]> =
    ZeroTrieSimpleAscii::from_sorted_str_tuples(&[
        ("bar", 2),
        ("bazzoo", 3),
        ("foo", 1),
    ]);

assert_eq!(TRIE.get(b"foo"), Some(1));
assert_eq!(TRIE.get(b"bar"), Some(2));
assert_eq!(TRIE.get(b"bazzoo"), Some(3));
assert_eq!(TRIE.get(b"unknown"), None);
```

Panics if the strings are not ASCII:

```compile_fail,E0080
# use zerotrie::ZeroTrieSimpleAscii;
const TRIE: ZeroTrieSimpleAscii<[u8; 100]> = ZeroTrieSimpleAscii::from_sorted_str_tuples(&[
    ("bár", 2),
    ("båzzöo", 3),
    ("foo", 1),
]);
```

```rust
fn from_sorted_str_tuples(tuples: &[(&str, usize)]) -> Self
```



## zerotrie::zerotrie::ZeroTrieSimpleAscii::from_sorted_u8_tuples

*Function*

**Const Constructor:** Creates an [`ZeroTrieSimpleAscii`] from a sorted slice of keys and values.

This function needs to know the exact length of the resulting trie at compile time. To
figure out `N`, first set `N` to be too large (say 0xFFFF), then look at the resulting
compile error which will tell you how to set `N`, like this:

> the evaluated program panicked at 'Buffer too large. Size needed: 17'

That error message says you need to set `N` to 17.

Also see [`Self::from_sorted_str_tuples`].

# Panics

Panics if `items` is not sorted or if `N` is not correct.

# Examples

Create a `const` [`ZeroTrieSimpleAscii`](crate::ZeroTrieSimpleAscii) at compile time:

```
use zerotrie::ZeroTrieSimpleAscii;

// The required capacity for this trie happens to be 17 bytes
const TRIE: ZeroTrieSimpleAscii<[u8; 17]> =
    ZeroTrieSimpleAscii::from_sorted_u8_tuples(&[
        (b"bar", 2),
        (b"bazzoo", 3),
        (b"foo", 1),
    ]);

assert_eq!(TRIE.get(b"foo"), Some(1));
assert_eq!(TRIE.get(b"bar"), Some(2));
assert_eq!(TRIE.get(b"bazzoo"), Some(3));
assert_eq!(TRIE.get(b"unknown"), None);
```

Panics if strings are not sorted:

```compile_fail,E0080
# use zerotrie::ZeroTrieSimpleAscii;
const TRIE: ZeroTrieSimpleAscii<[u8; 17]> = ZeroTrieSimpleAscii::from_sorted_u8_tuples(&[
    (b"foo", 1),
    (b"bar", 2),
    (b"bazzoo", 3),
]);
```

Panics if capacity is too small:

```compile_fail,E0080
# use zerotrie::ZeroTrieSimpleAscii;
const TRIE: ZeroTrieSimpleAscii<[u8; 15]> = ZeroTrieSimpleAscii::from_sorted_u8_tuples(&[
    (b"bar", 2),
    (b"bazzoo", 3),
    (b"foo", 1),
]);
```

Panics if capacity is too large:

```compile_fail,E0080
# use zerotrie::ZeroTrieSimpleAscii;
const TRIE: ZeroTrieSimpleAscii<[u8; 20]> = ZeroTrieSimpleAscii::from_sorted_u8_tuples(&[
    (b"bar", 2),
    (b"bazzoo", 3),
    (b"foo", 1),
]);
```

```rust
fn from_sorted_u8_tuples(tuples: &[(&[u8], usize)]) -> Self
```



