**glob**

# Module: glob

## Contents

**Structs**

- [`GlobError`](#globerror) - A glob iteration error.
- [`MatchOptions`](#matchoptions) - Configuration options to modify the behaviour of `Pattern::matches_with(..)`.
- [`Paths`](#paths) - An iterator that yields `Path`s from the filesystem that match a particular
- [`Pattern`](#pattern) - A compiled Unix shell style pattern.
- [`PatternError`](#patternerror) - A pattern parsing error.

**Functions**

- [`glob`](#glob) - Return an iterator that produces all the `Path`s that match the given
- [`glob_with`](#glob_with) - Return an iterator that produces all the `Path`s that match the given

**Type Aliases**

- [`GlobResult`](#globresult) - An alias for a glob iteration result.

---

## glob::GlobError

*Struct*

A glob iteration error.

This is typically returned when a particular path cannot be read
to determine if its contents match the glob pattern. This is possible
if the program lacks the appropriate permissions, for example.

**Methods:**

- `fn path(self: &Self) -> &Path` - The Path that the error corresponds to.
- `fn error(self: &Self) -> &io::Error` - The error in question.
- `fn into_error(self: Self) -> io::Error` - Consumes self, returning the _raw_ underlying `io::Error`

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn description(self: &Self) -> &str`
  - `fn cause(self: &Self) -> Option<&dyn Error>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## glob::GlobResult

*Type Alias*: `Result<std::path::PathBuf, GlobError>`

An alias for a glob iteration result.

This represents either a matched path or a glob iteration error,
such as failing to read a particular directory's contents.



## glob::MatchOptions

*Struct*

Configuration options to modify the behaviour of `Pattern::matches_with(..)`.

**Fields:**
- `case_sensitive: bool` - Whether or not patterns should be matched in a case-sensitive manner.
- `require_literal_separator: bool` - Whether or not path-component separator characters (e.g. `/` on
- `require_literal_leading_dot: bool` - Whether or not paths that contain components that start with a `.`

**Methods:**

- `fn new() -> Self` - Constructs a new `MatchOptions` with default field values. This is used

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## glob::Paths

*Struct*

An iterator that yields `Path`s from the filesystem that match a particular
pattern.

Note that it yields `GlobResult` in order to report any `IoErrors` that may
arise during iteration. If a directory matches but is unreadable,
thereby preventing its contents from being checked for matches, a
`GlobError` is returned to express this.

See the `glob` function for more details.

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<GlobResult>`



## glob::Pattern

*Struct*

A compiled Unix shell style pattern.

- `?` matches any single character.

- `*` matches any (possibly empty) sequence of characters.

- `**` matches the current directory and arbitrary
  subdirectories. To match files in arbitrary subdirectories, use
  `**/*`.

  This sequence **must** form a single path component, so both
  `**a` and `b**` are invalid and will result in an error.  A
  sequence of more than two consecutive `*` characters is also
  invalid.

- `[...]` matches any character inside the brackets.  Character sequences
  can also specify ranges of characters, as ordered by Unicode, so e.g.
  `[0-9]` specifies any character between 0 and 9 inclusive. An unclosed
  bracket is invalid.

- `[!...]` is the negation of `[...]`, i.e. it matches any characters
  **not** in the brackets.

- The metacharacters `?`, `*`, `[`, `]` can be matched by using brackets
  (e.g. `[?]`).  When a `]` occurs immediately following `[` or `[!` then it
  is interpreted as being part of, rather then ending, the character set, so
  `]` and NOT `]` can be matched by `[]]` and `[!]]` respectively.  The `-`
  character can be specified inside a character sequence pattern by placing
  it at the start or the end, e.g. `[abc-]`.

**Methods:**

- `fn new(pattern: &str) -> Result<Self, PatternError>` - This function compiles Unix shell style patterns.
- `fn escape(s: &str) -> String` - Escape metacharacters within the given string by surrounding them in
- `fn matches(self: &Self, str: &str) -> bool` - Return if the given `str` matches this `Pattern` using the default
- `fn matches_path(self: &Self, path: &Path) -> bool` - Return if the given `Path`, when converted to a `str`, matches this
- `fn matches_with(self: &Self, str: &str, options: MatchOptions) -> bool` - Return if the given `str` matches this `Pattern` using the specified
- `fn matches_path_with(self: &Self, path: &Path, options: MatchOptions) -> bool` - Return if the given `Path`, when converted to a `str`, matches this
- `fn as_str(self: &Self) -> &str` - Access the original glob pattern.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **FromStr**
  - `fn from_str(s: &str) -> Result<Self, PatternError>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



## glob::PatternError

*Struct*

A pattern parsing error.

**Fields:**
- `pos: usize` - The approximate character index of where the error occurred.
- `msg: &'static str` - A message describing the error.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Error**
  - `fn description(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## glob::glob

*Function*

Return an iterator that produces all the `Path`s that match the given
pattern using default match options, which may be absolute or relative to
the current working directory.

This may return an error if the pattern is invalid.

This method uses the default match options and is equivalent to calling
`glob_with(pattern, MatchOptions::new())`. Use `glob_with` directly if you
want to use non-default match options.

When iterating, each result is a `GlobResult` which expresses the
possibility that there was an `IoError` when attempting to read the contents
of the matched path.  In other words, each item returned by the iterator
will either be an `Ok(Path)` if the path matched, or an `Err(GlobError)` if
the path (partially) matched _but_ its contents could not be read in order
to determine if its contents matched.

See the `Paths` documentation for more information.

# Examples

Consider a directory `/media/pictures` containing only the files
`kittens.jpg`, `puppies.jpg` and `hamsters.gif`:

```rust,no_run
use glob::glob;

for entry in glob("/media/pictures/*.jpg").unwrap() {
    match entry {
        Ok(path) => println!("{:?}", path.display()),

        // if the path matched but was unreadable,
        // thereby preventing its contents from matching
        Err(e) => println!("{:?}", e),
    }
}
```

The above code will print:

```ignore
/media/pictures/kittens.jpg
/media/pictures/puppies.jpg
```

If you want to ignore unreadable paths, you can use something like
`filter_map`:

```rust
use glob::glob;
use std::result::Result;

for path in glob("/media/pictures/*.jpg").unwrap().filter_map(Result::ok) {
    println!("{}", path.display());
}
```
Paths are yielded in alphabetical order.

```rust
fn glob(pattern: &str) -> Result<Paths, PatternError>
```



## glob::glob_with

*Function*

Return an iterator that produces all the `Path`s that match the given
pattern using the specified match options, which may be absolute or relative
to the current working directory.

This may return an error if the pattern is invalid.

This function accepts Unix shell style patterns as described by
`Pattern::new(..)`.  The options given are passed through unchanged to
`Pattern::matches_with(..)` with the exception that
`require_literal_separator` is always set to `true` regardless of the value
passed to this function.

Paths are yielded in alphabetical order.

```rust
fn glob_with(pattern: &str, options: MatchOptions) -> Result<Paths, PatternError>
```



