**smol_str**

# Module: smol_str

## Contents

**Macros**

- [`format_smolstr`](#format_smolstr) - Formats arguments to a [`SmolStr`], potentially without allocating.

**Structs**

- [`SmolStr`](#smolstr) - A `SmolStr` is a string type that has the following properties:

**Traits**

- [`StrExt`](#strext) - [`str`] methods producing [`SmolStr`]s.
- [`ToSmolStr`](#tosmolstr) - Convert value to [`SmolStr`] using [`fmt::Display`], potentially without allocating.

---

## smol_str::SmolStr

*Struct*

A `SmolStr` is a string type that has the following properties:

* `size_of::<SmolStr>() == 24` (therefor `== size_of::<String>()` on 64 bit platforms)
* `Clone` is `O(1)`
* Strings are stack-allocated if they are:
    * Up to 23 bytes long
    * Longer than 23 bytes, but substrings of `WS` (see below). Such strings consist
    solely of consecutive newlines, followed by consecutive spaces
* If a string does not satisfy the aforementioned conditions, it is heap-allocated
* Additionally, a `SmolStr` can be explicitely created from a `&'static str` without allocation

Unlike `String`, however, `SmolStr` is immutable. The primary use case for
`SmolStr` is a good enough default storage for tokens of typical programming
languages. Strings consisting of a series of newlines, followed by a series of
whitespace are a typical pattern in computer programs because of indentation.
Note that a specialized interner might be a better solution for some use cases.

`WS`: A string of 32 newlines followed by 128 spaces.

**Tuple Struct**: `()`

**Methods:**

- `fn new_inline_from_ascii(len: usize, bytes: &[u8]) -> SmolStr`
- `fn new_inline(text: &str) -> SmolStr` - Constructs inline variant of `SmolStr`.
- `fn new_static(text: &'static str) -> SmolStr` - Constructs a `SmolStr` from a statically allocated string.
- `fn new<T>(text: T) -> SmolStr`
- `fn as_str(self: &Self) -> &str`
- `fn to_string(self: &Self) -> String`
- `fn len(self: &Self) -> usize`
- `fn is_empty(self: &Self) -> bool`
- `fn is_heap_allocated(self: &Self) -> bool`

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(text: String) -> Self`
- **Default**
  - `fn default() -> SmolStr`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> SmolStr`
- **From**
  - `fn from(s: &String) -> SmolStr`
- **PartialEq**
  - `fn eq(self: &Self, other: &str) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, hasher: & mut H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **PartialEq**
  - `fn eq(self: &Self, other: &&'a String) -> bool`
- **From**
  - `fn from(s: Cow<'a, str>) -> SmolStr`
- **From**
  - `fn from(s: & mut str) -> SmolStr`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> SmolStr`
- **From**
  - `fn from(s: &str) -> SmolStr`
- **FromStr**
  - `fn from_str(s: &str) -> Result<SmolStr, <Self as >::Err>`
- **From**
  - `fn from(s: Arc<str>) -> SmolStr`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &SmolStr) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &String) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &SmolStr) -> bool`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **From**
  - `fn from(s: Box<str>) -> SmolStr`
- **Deref**
  - `fn deref(self: &Self) -> &str`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> SmolStr`
- **Borrow**
  - `fn borrow(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &SmolStr) -> Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &&'a str) -> bool`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`
- **FromIterator**
  - `fn from_iter<I>(iter: I) -> SmolStr`



## smol_str::StrExt

*Trait*

[`str`] methods producing [`SmolStr`]s.

**Methods:**

- `to_lowercase_smolstr`: Returns the lowercase equivalent of this string slice as a new [`SmolStr`],
- `to_uppercase_smolstr`: Returns the uppercase equivalent of this string slice as a new [`SmolStr`],
- `to_ascii_lowercase_smolstr`: Returns the ASCII lowercase equivalent of this string slice as a new [`SmolStr`],
- `to_ascii_uppercase_smolstr`: Returns the ASCII uppercase equivalent of this string slice as a new [`SmolStr`],
- `replace_smolstr`: Replaces all matches of a &str with another &str returning a new [`SmolStr`],
- `replacen_smolstr`: Replaces first N matches of a &str with another &str returning a new [`SmolStr`],



## smol_str::ToSmolStr

*Trait*

Convert value to [`SmolStr`] using [`fmt::Display`], potentially without allocating.

Almost identical to [`ToString`], but converts to `SmolStr` instead.

**Methods:**

- `to_smolstr`



## smol_str::format_smolstr

*Declarative Macro*

Formats arguments to a [`SmolStr`], potentially without allocating.

See [`alloc::format!`] or [`format_args!`] for syntax documentation.

```rust
macro_rules! format_smolstr {
    ($($tt:tt)*) => { ... };
}
```



