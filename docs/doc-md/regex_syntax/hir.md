**regex_syntax > hir**

# Module: hir

## Contents

**Modules**

- [`literal`](#literal) - Provides literal extraction from `Hir` expressions.
- [`print`](#print) - This module provides a regular expression printer for `Hir`.
- [`translate`](#translate) - Defines a translator that converts an `Ast` to an `Hir`.

**Structs**

- [`Capture`](#capture) - The high-level intermediate representation for a capturing group.
- [`ClassBytes`](#classbytes) - A set of characters represented by arbitrary bytes.
- [`ClassBytesIter`](#classbytesiter) - An iterator over all ranges in a byte character class.
- [`ClassBytesRange`](#classbytesrange) - A single range of characters represented by arbitrary bytes.
- [`ClassUnicode`](#classunicode) - A set of characters represented by Unicode scalar values.
- [`ClassUnicodeIter`](#classunicodeiter) - An iterator over all ranges in a Unicode character class.
- [`ClassUnicodeRange`](#classunicoderange) - A single range of characters represented by Unicode scalar values.
- [`Error`](#error) - An error that can occur while translating an `Ast` to a `Hir`.
- [`Hir`](#hir) - A high-level intermediate representation (HIR) for a regular expression.
- [`Literal`](#literal) - The high-level intermediate representation of a literal.
- [`LookSet`](#lookset) - A set of look-around assertions.
- [`LookSetIter`](#looksetiter) - An iterator over all look-around assertions in a [`LookSet`].
- [`Properties`](#properties) - A type that collects various properties of an HIR value.
- [`Repetition`](#repetition) - The high-level intermediate representation of a repetition operator.

**Enums**

- [`Class`](#class) - The high-level intermediate representation of a character class.
- [`Dot`](#dot) - A type describing the different flavors of `.`.
- [`ErrorKind`](#errorkind) - The type of an error that occurred while building an `Hir`.
- [`HirKind`](#hirkind) - The underlying kind of an arbitrary [`Hir`] expression.
- [`Look`](#look) - The high-level intermediate representation for a look-around assertion.

---

## regex_syntax::hir::Capture

*Struct*

The high-level intermediate representation for a capturing group.

A capturing group always has an index and a child expression. It may
also have a name associated with it (e.g., `(?P<foo>\w)`), but it's not
necessary.

Note that there is no explicit representation of a non-capturing group
in a `Hir`. Instead, non-capturing grouping is handled automatically by
the recursive structure of the `Hir` itself.

**Fields:**
- `index: u32` - The capture index of the capture.
- `name: Option<alloc::boxed::Box<str>>` - The name of the capture, if it exists.
- `sub: alloc::boxed::Box<Hir>` - The expression inside the capturing group, which may be empty.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::Class

*Enum*

The high-level intermediate representation of a character class.

A character class corresponds to a set of characters. A character is either
defined by a Unicode scalar value or a byte.

A character class, regardless of its character type, is represented by a
sequence of non-overlapping non-adjacent ranges of characters.

There are no guarantees about which class variant is used. Generally
speaking, the Unicode variant is used whenever a class needs to contain
non-ASCII Unicode scalar values. But the Unicode variant can be used even
when Unicode mode is disabled. For example, at the time of writing, the
regex `(?-u:a|\xc2\xa0)` will compile down to HIR for the Unicode class
`[a\u00A0]` due to optimizations.

Note that `Bytes` variant may be produced even when it exclusively matches
valid UTF-8. This is because a `Bytes` variant represents an intention by
the author of the regular expression to disable Unicode mode, which in turn
impacts the semantics of case insensitive matching. For example, `(?i)k`
and `(?i-u)k` will not match the same set of strings.

**Variants:**
- `Unicode(ClassUnicode)` - A set of characters represented by Unicode scalar values.
- `Bytes(ClassBytes)` - A set of characters represented by arbitrary bytes (one byte per

**Methods:**

- `fn case_fold_simple(self: & mut Self)` - Apply Unicode simple case folding to this character class, in place.
- `fn try_case_fold_simple(self: & mut Self) -> core::result::Result<(), CaseFoldError>` - Apply Unicode simple case folding to this character class, in place.
- `fn negate(self: & mut Self)` - Negate this character class in place.
- `fn is_utf8(self: &Self) -> bool` - Returns true if and only if this character class will only ever match
- `fn minimum_len(self: &Self) -> Option<usize>` - Returns the length, in bytes, of the smallest string matched by this
- `fn maximum_len(self: &Self) -> Option<usize>` - Returns the length, in bytes, of the longest string matched by this
- `fn is_empty(self: &Self) -> bool` - Returns true if and only if this character class is empty. That is,
- `fn literal(self: &Self) -> Option<Vec<u8>>` - If this class consists of exactly one element (whether a codepoint or a

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`



## regex_syntax::hir::ClassBytes

*Struct*

A set of characters represented by arbitrary bytes.

Each byte corresponds to one character.

**Methods:**

- `fn new<I>(ranges: I) -> ClassBytes` - Create a new class from a sequence of ranges.
- `fn empty() -> ClassBytes` - Create a new class with no ranges.
- `fn push(self: & mut Self, range: ClassBytesRange)` - Add a new range to this set.
- `fn iter(self: &Self) -> ClassBytesIter` - Return an iterator over all ranges in this class.
- `fn ranges(self: &Self) -> &[ClassBytesRange]` - Return the underlying ranges as a slice.
- `fn case_fold_simple(self: & mut Self)` - Expand this character class such that it contains all case folded
- `fn negate(self: & mut Self)` - Negate this byte class.
- `fn union(self: & mut Self, other: &ClassBytes)` - Union this byte class with the given byte class, in place.
- `fn intersect(self: & mut Self, other: &ClassBytes)` - Intersect this byte class with the given byte class, in place.
- `fn difference(self: & mut Self, other: &ClassBytes)` - Subtract the given byte class from this byte class, in place.
- `fn symmetric_difference(self: & mut Self, other: &ClassBytes)` - Compute the symmetric difference of the given byte classes, in place.
- `fn is_ascii(self: &Self) -> bool` - Returns true if and only if this character class will either match
- `fn minimum_len(self: &Self) -> Option<usize>` - Returns the length, in bytes, of the smallest string matched by this
- `fn maximum_len(self: &Self) -> Option<usize>` - Returns the length, in bytes, of the longest string matched by this
- `fn literal(self: &Self) -> Option<Vec<u8>>` - If this class consists of exactly one byte, then return it as
- `fn to_unicode_class(self: &Self) -> Option<ClassUnicode>` - If this class consists of only ASCII ranges, then return its

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::hir::ClassBytesIter

*Struct*

An iterator over all ranges in a byte character class.

The lifetime `'a` refers to the lifetime of the underlying class.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a ClassBytesRange>`



## regex_syntax::hir::ClassBytesRange

*Struct*

A single range of characters represented by arbitrary bytes.

The range is closed. That is, the start and end of the range are included
in the range.

**Methods:**

- `fn new(start: u8, end: u8) -> ClassBytesRange` - Create a new byte range for a character class.
- `fn start(self: &Self) -> u8` - Return the start of this range.
- `fn end(self: &Self) -> u8` - Return the end of this range.
- `fn len(self: &Self) -> usize` - Returns the number of bytes in this range.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`



## regex_syntax::hir::ClassUnicode

*Struct*

A set of characters represented by Unicode scalar values.

**Methods:**

- `fn new<I>(ranges: I) -> ClassUnicode` - Create a new class from a sequence of ranges.
- `fn empty() -> ClassUnicode` - Create a new class with no ranges.
- `fn push(self: & mut Self, range: ClassUnicodeRange)` - Add a new range to this set.
- `fn iter(self: &Self) -> ClassUnicodeIter` - Return an iterator over all ranges in this class.
- `fn ranges(self: &Self) -> &[ClassUnicodeRange]` - Return the underlying ranges as a slice.
- `fn case_fold_simple(self: & mut Self)` - Expand this character class such that it contains all case folded
- `fn try_case_fold_simple(self: & mut Self) -> core::result::Result<(), CaseFoldError>` - Expand this character class such that it contains all case folded
- `fn negate(self: & mut Self)` - Negate this character class.
- `fn union(self: & mut Self, other: &ClassUnicode)` - Union this character class with the given character class, in place.
- `fn intersect(self: & mut Self, other: &ClassUnicode)` - Intersect this character class with the given character class, in
- `fn difference(self: & mut Self, other: &ClassUnicode)` - Subtract the given character class from this character class, in place.
- `fn symmetric_difference(self: & mut Self, other: &ClassUnicode)` - Compute the symmetric difference of the given character classes, in
- `fn is_ascii(self: &Self) -> bool` - Returns true if and only if this character class will either match
- `fn minimum_len(self: &Self) -> Option<usize>` - Returns the length, in bytes, of the smallest string matched by this
- `fn maximum_len(self: &Self) -> Option<usize>` - Returns the length, in bytes, of the longest string matched by this
- `fn literal(self: &Self) -> Option<Vec<u8>>` - If this class consists of exactly one codepoint, then return it as
- `fn to_byte_class(self: &Self) -> Option<ClassBytes>` - If this class consists of only ASCII ranges, then return its

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::hir::ClassUnicodeIter

*Struct*

An iterator over all ranges in a Unicode character class.

The lifetime `'a` refers to the lifetime of the underlying class.

**Generic Parameters:**
- 'a

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<&'a ClassUnicodeRange>`



## regex_syntax::hir::ClassUnicodeRange

*Struct*

A single range of characters represented by Unicode scalar values.

The range is closed. That is, the start and end of the range are included
in the range.

**Methods:**

- `fn new(start: char, end: char) -> ClassUnicodeRange` - Create a new Unicode scalar value range for a character class.
- `fn start(self: &Self) -> char` - Return the start of this range.
- `fn end(self: &Self) -> char` - Return the end of this range.
- `fn len(self: &Self) -> usize` - Returns the number of codepoints in this range.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::Dot

*Enum*

A type describing the different flavors of `.`.

This type is meant to be used with [`Hir::dot`], which is a convenience
routine for building HIR values derived from the `.` regex.

**Variants:**
- `AnyChar` - Matches the UTF-8 encoding of any Unicode scalar value.
- `AnyByte` - Matches any byte value.
- `AnyCharExcept(char)` - Matches the UTF-8 encoding of any Unicode scalar value except for the
- `AnyCharExceptLF` - Matches the UTF-8 encoding of any Unicode scalar value except for `\n`.
- `AnyCharExceptCRLF` - Matches the UTF-8 encoding of any Unicode scalar value except for `\r`
- `AnyByteExcept(u8)` - Matches any byte value except for the `u8` given.
- `AnyByteExceptLF` - Matches any byte value except for `\n`.
- `AnyByteExceptCRLF` - Matches any byte value except for `\r` and `\n`.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::Error

*Struct*

An error that can occur while translating an `Ast` to a `Hir`.

**Methods:**

- `fn kind(self: &Self) -> &ErrorKind` - Return the type of this error.
- `fn pattern(self: &Self) -> &str` - The original pattern string in which this error occurred.
- `fn span(self: &Self) -> &Span` - Return the span at which this error occurred.

**Traits:** Error, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::hir::ErrorKind

*Enum*

The type of an error that occurred while building an `Hir`.

This error type is marked as `non_exhaustive`. This means that adding a
new variant is not considered a breaking change.

**Variants:**
- `UnicodeNotAllowed` - This error occurs when a Unicode feature is used when Unicode
- `InvalidUtf8` - This error occurs when translating a pattern that could match a byte
- `InvalidLineTerminator` - This error occurs when one uses a non-ASCII byte for a line terminator,
- `UnicodePropertyNotFound` - This occurs when an unrecognized Unicode property name could not
- `UnicodePropertyValueNotFound` - This occurs when an unrecognized Unicode property value could not
- `UnicodePerlClassNotFound` - This occurs when a Unicode-aware Perl character class (`\w`, `\s` or
- `UnicodeCaseUnavailable` - This occurs when the Unicode simple case mapping tables are not

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::Hir

*Struct*

A high-level intermediate representation (HIR) for a regular expression.

An HIR value is a combination of a [`HirKind`] and a set of [`Properties`].
An `HirKind` indicates what kind of regular expression it is (a literal,
a repetition, a look-around assertion, etc.), where as a `Properties`
describes various facts about the regular expression. For example, whether
it matches UTF-8 or if it matches the empty string.

The HIR of a regular expression represents an intermediate step between
its abstract syntax (a structured description of the concrete syntax) and
an actual regex matcher. The purpose of HIR is to make regular expressions
easier to analyze. In particular, the AST is much more complex than the
HIR. For example, while an AST supports arbitrarily nested character
classes, the HIR will flatten all nested classes into a single set. The HIR
will also "compile away" every flag present in the concrete syntax. For
example, users of HIR expressions never need to worry about case folding;
it is handled automatically by the translator (e.g., by translating
`(?i:A)` to `[aA]`).

The specific type of an HIR expression can be accessed via its `kind`
or `into_kind` methods. This extra level of indirection exists for two
reasons:

1. Construction of an HIR expression *must* use the constructor methods on
this `Hir` type instead of building the `HirKind` values directly. This
permits construction to enforce invariants like "concatenations always
consist of two or more sub-expressions."
2. Every HIR expression contains attributes that are defined inductively,
and can be computed cheaply during the construction process. For example,
one such attribute is whether the expression must match at the beginning of
the haystack.

In particular, if you have an `HirKind` value, then there is intentionally
no way to build an `Hir` value from it. You instead need to do case
analysis on the `HirKind` value and build the `Hir` value using its smart
constructors.

# UTF-8

If the HIR was produced by a translator with
[`TranslatorBuilder::utf8`](translate::TranslatorBuilder::utf8) enabled,
then the HIR is guaranteed to match UTF-8 exclusively for all non-empty
matches.

For empty matches, those can occur at any position. It is the
responsibility of the regex engine to determine whether empty matches are
permitted between the code units of a single codepoint.

# Stack space

This type defines its own destructor that uses constant stack space and
heap space proportional to the size of the HIR.

Also, an `Hir`'s `fmt::Display` implementation prints an HIR as a regular
expression pattern string, and uses constant stack space and heap space
proportional to the size of the `Hir`. The regex it prints is guaranteed to
be _semantically_ equivalent to the original concrete syntax, but it may
look very different. (And potentially not practically readable by a human.)

An `Hir`'s `fmt::Debug` implementation currently does not use constant
stack space. The implementation will also suppress some details (such as
the `Properties` inlined into every `Hir` value to make it less noisy).

**Methods:**

- `fn empty() -> Hir` - Returns an empty HIR expression.
- `fn fail() -> Hir` - Returns an HIR expression that can never match anything. That is,
- `fn literal<B>(lit: B) -> Hir` - Creates a literal HIR expression.
- `fn class(class: Class) -> Hir` - Creates a class HIR expression. The class may either be defined over
- `fn look(look: Look) -> Hir` - Creates a look-around assertion HIR expression.
- `fn repetition(rep: Repetition) -> Hir` - Creates a repetition HIR expression.
- `fn capture(capture: Capture) -> Hir` - Creates a capture HIR expression.
- `fn concat(subs: Vec<Hir>) -> Hir` - Returns the concatenation of the given expressions.
- `fn alternation(subs: Vec<Hir>) -> Hir` - Returns the alternation of the given expressions.
- `fn dot(dot: Dot) -> Hir` - Returns an HIR expression for `.`.
- `fn kind(self: &Self) -> &HirKind` - Returns a reference to the underlying HIR kind.
- `fn into_kind(self: Self) -> HirKind` - Consumes ownership of this HIR expression and returns its underlying
- `fn properties(self: &Self) -> &Properties` - Returns the properties computed for this `Hir`.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Drop**
  - `fn drop(self: & mut Self)`



## regex_syntax::hir::HirKind

*Enum*

The underlying kind of an arbitrary [`Hir`] expression.

An `HirKind` is principally useful for doing case analysis on the type
of a regular expression. If you're looking to build new `Hir` values,
then you _must_ use the smart constructors defined on `Hir`, like
[`Hir::repetition`], to build new `Hir` values. The API intentionally does
not expose any way of building an `Hir` directly from an `HirKind`.

**Variants:**
- `Empty` - The empty regular expression, which matches everything, including the
- `Literal(Literal)` - A literal string that matches exactly these bytes.
- `Class(Class)` - A single character class that matches any of the characters in the
- `Look(Look)` - A look-around assertion. A look-around match always has zero length.
- `Repetition(Repetition)` - A repetition operation applied to a sub-expression.
- `Capture(Capture)` - A capturing group, which contains a sub-expression.
- `Concat(alloc::vec::Vec<Hir>)` - A concatenation of expressions.
- `Alternation(alloc::vec::Vec<Hir>)` - An alternation of expressions.

**Methods:**

- `fn subs(self: &Self) -> &[Hir]` - Returns a slice of this kind's sub-expressions, if any.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::Literal

*Struct*

The high-level intermediate representation of a literal.

A literal corresponds to `0` or more bytes that should be matched
literally. The smart constructors defined on `Hir` will automatically
concatenate adjacent literals into one literal, and will even automatically
replace empty literals with `Hir::empty()`.

Note that despite a literal being represented by a sequence of bytes, its
`Debug` implementation will attempt to print it as a normal string. (That
is, not a sequence of decimal numbers.)

**Tuple Struct**: `(alloc::boxed::Box<[u8]>)`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::Look

*Enum*

The high-level intermediate representation for a look-around assertion.

An assertion match is always zero-length. Also called an "empty match."

**Variants:**
- `Start` - Match the beginning of text. Specifically, this matches at the starting
- `End` - Match the end of text. Specifically, this matches at the ending
- `StartLF` - Match the beginning of a line or the beginning of text. Specifically,
- `EndLF` - Match the end of a line or the end of text. Specifically, this matches
- `StartCRLF` - Match the beginning of a line or the beginning of text. Specifically,
- `EndCRLF` - Match the end of a line or the end of text. Specifically, this matches
- `WordAscii` - Match an ASCII-only word boundary. That is, this matches a position
- `WordAsciiNegate` - Match an ASCII-only negation of a word boundary.
- `WordUnicode` - Match a Unicode-aware word boundary. That is, this matches a position
- `WordUnicodeNegate` - Match a Unicode-aware negation of a word boundary.
- `WordStartAscii` - Match the start of an ASCII-only word boundary. That is, this matches a
- `WordEndAscii` - Match the end of an ASCII-only word boundary. That is, this matches
- `WordStartUnicode` - Match the start of a Unicode word boundary. That is, this matches a
- `WordEndUnicode` - Match the end of a Unicode word boundary. That is, this matches a
- `WordStartHalfAscii` - Match the start half of an ASCII-only word boundary. That is, this
- `WordEndHalfAscii` - Match the end half of an ASCII-only word boundary. That is, this
- `WordStartHalfUnicode` - Match the start half of a Unicode word boundary. That is, this matches
- `WordEndHalfUnicode` - Match the end half of a Unicode word boundary. That is, this matches

**Methods:**

- `fn reversed(self: Self) -> Look` - Flip the look-around assertion to its equivalent for reverse searches.
- `fn as_repr(self: Self) -> u32` - Return the underlying representation of this look-around enumeration
- `fn from_repr(repr: u32) -> Option<Look>` - Given the underlying representation of a `Look` value, return the
- `fn as_char(self: Self) -> char` - Returns a convenient single codepoint representation of this

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::hir::LookSet

*Struct*

A set of look-around assertions.

This is useful for efficiently tracking look-around assertions. For
example, an [`Hir`] provides properties that return `LookSet`s.

**Fields:**
- `bits: u32` - The underlying representation this set is exposed to make it possible

**Methods:**

- `fn empty() -> LookSet` - Create an empty set of look-around assertions.
- `fn full() -> LookSet` - Create a full set of look-around assertions.
- `fn singleton(look: Look) -> LookSet` - Create a look-around set containing the look-around assertion given.
- `fn len(self: Self) -> usize` - Returns the total number of look-around assertions in this set.
- `fn is_empty(self: Self) -> bool` - Returns true if and only if this set is empty.
- `fn contains(self: Self, look: Look) -> bool` - Returns true if and only if the given look-around assertion is in this
- `fn contains_anchor(self: &Self) -> bool` - Returns true if and only if this set contains any anchor assertions.
- `fn contains_anchor_haystack(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of
- `fn contains_anchor_line(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of line"
- `fn contains_anchor_lf(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of line"
- `fn contains_anchor_crlf(self: &Self) -> bool` - Returns true if and only if this set contains any "start/end of line"
- `fn contains_word(self: Self) -> bool` - Returns true if and only if this set contains any word boundary or
- `fn contains_word_unicode(self: Self) -> bool` - Returns true if and only if this set contains any Unicode word boundary
- `fn contains_word_ascii(self: Self) -> bool` - Returns true if and only if this set contains any ASCII word boundary
- `fn iter(self: Self) -> LookSetIter` - Returns an iterator over all of the look-around assertions in this set.
- `fn insert(self: Self, look: Look) -> LookSet` - Return a new set that is equivalent to the original, but with the given
- `fn set_insert(self: & mut Self, look: Look)` - Updates this set in place with the result of inserting the given
- `fn remove(self: Self, look: Look) -> LookSet` - Return a new set that is equivalent to the original, but with the given
- `fn set_remove(self: & mut Self, look: Look)` - Updates this set in place with the result of removing the given
- `fn subtract(self: Self, other: LookSet) -> LookSet` - Returns a new set that is the result of subtracting the given set from
- `fn set_subtract(self: & mut Self, other: LookSet)` - Updates this set in place with the result of subtracting the given set
- `fn union(self: Self, other: LookSet) -> LookSet` - Returns a new set that is the union of this and the one given.
- `fn set_union(self: & mut Self, other: LookSet)` - Updates this set in place with the result of unioning it with the one
- `fn intersect(self: Self, other: LookSet) -> LookSet` - Returns a new set that is the intersection of this and the one given.
- `fn set_intersect(self: & mut Self, other: LookSet)` - Updates this set in place with the result of intersecting it with the
- `fn read_repr(slice: &[u8]) -> LookSet` - Return a `LookSet` from the slice given as a native endian 32-bit
- `fn write_repr(self: Self, slice: & mut [u8])` - Write a `LookSet` as a native endian 32-bit integer to the beginning

**Traits:** Copy, Eq

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::hir::LookSetIter

*Struct*

An iterator over all look-around assertions in a [`LookSet`].

This iterator is created by [`LookSet::iter`].

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Iterator**
  - `fn next(self: & mut Self) -> Option<Look>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::hir::Properties

*Struct*

A type that collects various properties of an HIR value.

Properties are always scalar values and represent meta data that is
computed inductively on an HIR value. Properties are defined for all
HIR values.

All methods on a `Properties` value take constant time and are meant to
be cheap to call.

**Tuple Struct**: `()`

**Methods:**

- `fn minimum_len(self: &Self) -> Option<usize>` - Returns the length (in bytes) of the smallest string matched by this
- `fn maximum_len(self: &Self) -> Option<usize>` - Returns the length (in bytes) of the longest string matched by this
- `fn look_set(self: &Self) -> LookSet` - Returns a set of all look-around assertions that appear at least once
- `fn look_set_prefix(self: &Self) -> LookSet` - Returns a set of all look-around assertions that appear as a prefix for
- `fn look_set_prefix_any(self: &Self) -> LookSet` - Returns a set of all look-around assertions that appear as a _possible_
- `fn look_set_suffix(self: &Self) -> LookSet` - Returns a set of all look-around assertions that appear as a suffix for
- `fn look_set_suffix_any(self: &Self) -> LookSet` - Returns a set of all look-around assertions that appear as a _possible_
- `fn is_utf8(self: &Self) -> bool` - Return true if and only if the corresponding HIR will always match
- `fn explicit_captures_len(self: &Self) -> usize` - Returns the total number of explicit capturing groups in the
- `fn static_explicit_captures_len(self: &Self) -> Option<usize>` - Returns the total number of explicit capturing groups that appear in
- `fn is_literal(self: &Self) -> bool` - Return true if and only if this HIR is a simple literal. This is
- `fn is_alternation_literal(self: &Self) -> bool` - Return true if and only if this HIR is either a simple literal or an
- `fn memory_usage(self: &Self) -> usize` - Returns the total amount of heap memory usage, in bytes, used by this
- `fn union<I, P>(props: I) -> Properties` - Returns a new set of properties that corresponds to the union of the

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::hir::Repetition

*Struct*

The high-level intermediate representation of a repetition operator.

A repetition operator permits the repetition of an arbitrary
sub-expression.

**Fields:**
- `min: u32` - The minimum range of the repetition.
- `max: Option<u32>` - The maximum range of the repetition.
- `greedy: bool` - Whether this repetition operator is greedy or not. A greedy operator
- `sub: alloc::boxed::Box<Hir>` - The expression being repeated.

**Methods:**

- `fn with(self: &Self, sub: Hir) -> Repetition` - Returns a new repetition with the same `min`, `max` and `greedy`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: literal

Provides literal extraction from `Hir` expressions.

An [`Extractor`] pulls literals out of [`Hir`] expressions and returns a
[`Seq`] of [`Literal`]s.

The purpose of literal extraction is generally to provide avenues for
optimizing regex searches. The main idea is that substring searches can be an
order of magnitude faster than a regex search. Therefore, if one can execute
a substring search to find candidate match locations and only run the regex
search at those locations, then it is possible for huge improvements in
performance to be realized.

With that said, literal optimizations are generally a black art because even
though substring search is generally faster, if the number of candidates
produced is high, then it can create a lot of overhead by ping-ponging between
the substring search and the regex search.

Here are some heuristics that might be used to help increase the chances of
effective literal optimizations:

* Stick to small [`Seq`]s. If you search for too many literals, it's likely
to lead to substring search that is only a little faster than a regex search,
and thus the overhead of using literal optimizations in the first place might
make things slower overall.
* The literals in your [`Seq`] shouldn't be too short. In general, longer is
better. A sequence corresponding to single bytes that occur frequently in the
haystack, for example, is probably a bad literal optimization because it's
likely to produce many false positive candidates. Longer literals are less
likely to match, and thus probably produce fewer false positives.
* If it's possible to estimate the approximate frequency of each byte according
to some pre-computed background distribution, it is possible to compute a score
of how "good" a `Seq` is. If a `Seq` isn't good enough, you might consider
skipping the literal optimization and just use the regex engine.

(It should be noted that there are always pathological cases that can make
any kind of literal optimization be a net slower result. This is why it
might be a good idea to be conservative, or to even provide a means for
literal optimizations to be dynamically disabled if they are determined to be
ineffective according to some measure.)

You're encouraged to explore the methods on [`Seq`], which permit shrinking
the size of sequences in a preference-order preserving fashion.

Finally, note that it isn't strictly necessary to use an [`Extractor`]. Namely,
an `Extractor` only uses public APIs of the [`Seq`] and [`Literal`] types,
so it is possible to implement your own extractor. For example, for n-grams
or "inner" literals (i.e., not prefix or suffix literals). The `Extractor`
is mostly responsible for the case analysis over `Hir` expressions. Much of
the "trickier" parts are how to combine literal sequences, and that is all
implemented on [`Seq`].



## Module: print

This module provides a regular expression printer for `Hir`.



## Module: translate

Defines a translator that converts an `Ast` to an `Hir`.



