**aho_corasick > util > search > Input**

# Module: util::search::Input

## Contents

**Functions**

- [`anchored`](#anchored) - Sets the anchor mode of a search.
- [`earliest`](#earliest) - Whether to execute an "earliest" search or not.
- [`is_done`](#is_done) - Return true if this input has been exhausted, which in turn means all
- [`new`](#new) - Create a new search configuration for the given haystack.
- [`range`](#range) - Like `Input::span`, but accepts any range instead.
- [`span`](#span) - Set the span for this search.

---

## aho_corasick::util::search::Input::anchored

*Function*

Sets the anchor mode of a search.

When a search is anchored (via [`Anchored::Yes`]), a match must begin
at the start of a search. When a search is not anchored (that's
[`Anchored::No`]), searchers will look for a match anywhere in the
haystack.

By default, the anchored mode is [`Anchored::No`].

# Support for anchored searches

Anchored or unanchored searches might not always be available,
depending on the type of searcher used and its configuration:

* [`noncontiguous::NFA`](crate::nfa::noncontiguous::NFA) always
supports both unanchored and anchored searches.
* [`contiguous::NFA`](crate::nfa::contiguous::NFA) always supports both
unanchored and anchored searches.
* [`dfa::DFA`](crate::dfa::DFA) supports only unanchored
searches by default.
[`dfa::Builder::start_kind`](crate::dfa::Builder::start_kind) can
be used to change the default to supporting both kinds of searches
or even just anchored searches.
* [`AhoCorasick`](crate::AhoCorasick) inherits the same setup as a
`DFA`. Namely, it only supports unanchored searches by default, but
[`AhoCorasickBuilder::start_kind`](crate::AhoCorasickBuilder::start_kind)
can change this.

If you try to execute a search using a `try_` ("fallible") method with
an unsupported anchor mode, then an error will be returned. For calls
to infallible search methods, a panic will result.

# Example

This demonstrates the differences between an anchored search and
an unanchored search. Notice that we build our `AhoCorasick` searcher
with [`StartKind::Both`] so that it supports both unanchored and
anchored searches simultaneously.

```
use aho_corasick::{
    AhoCorasick, Anchored, Input, MatchKind, StartKind,
};

let patterns = &["bcd"];
let haystack = "abcd";

let ac = AhoCorasick::builder()
    .start_kind(StartKind::Both)
    .build(patterns)
    .unwrap();

// Note that 'Anchored::No' is the default, so it doesn't need to
// be explicitly specified here.
let input = Input::new(haystack);
let mat = ac.try_find(input)?.expect("should have a match");
assert_eq!("bcd", &haystack[mat.span()]);

// While 'bcd' occurs in the haystack, it does not begin where our
// search begins, so no match is found.
let input = Input::new(haystack).anchored(Anchored::Yes);
assert_eq!(None, ac.try_find(input)?);

// However, if we start our search where 'bcd' starts, then we will
// find a match.
let input = Input::new(haystack).range(1..).anchored(Anchored::Yes);
let mat = ac.try_find(input)?.expect("should have a match");
assert_eq!("bcd", &haystack[mat.span()]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn anchored(self: Self, mode: Anchored) -> Input<'h>
```



## aho_corasick::util::search::Input::earliest

*Function*

Whether to execute an "earliest" search or not.

When running a non-overlapping search, an "earliest" search will
return the match location as early as possible. For example, given
the patterns `abc` and `b`, and a haystack of `abc`, a normal
leftmost-first search will return `abc` as a match. But an "earliest"
search will return as soon as it is known that a match occurs, which
happens once `b` is seen.

Note that when using [`MatchKind::Standard`], the "earliest" option
has no effect since standard semantics are already "earliest." Note
also that this has no effect in overlapping searches, since overlapping
searches also use standard semantics and report all possible matches.

This is disabled by default.

# Example

This example shows the difference between "earliest" searching and
normal leftmost searching.

```
use aho_corasick::{AhoCorasick, Anchored, Input, MatchKind, StartKind};

let patterns = &["abc", "b"];
let haystack = "abc";

let ac = AhoCorasick::builder()
    .match_kind(MatchKind::LeftmostFirst)
    .build(patterns)
    .unwrap();

// The normal leftmost-first match.
let input = Input::new(haystack);
let mat = ac.try_find(input)?.expect("should have a match");
assert_eq!("abc", &haystack[mat.span()]);

// The "earliest" possible match, even if it isn't leftmost-first.
let input = Input::new(haystack).earliest(true);
let mat = ac.try_find(input)?.expect("should have a match");
assert_eq!("b", &haystack[mat.span()]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn earliest(self: Self, yes: bool) -> Input<'h>
```



## aho_corasick::util::search::Input::is_done

*Function*

Return true if this input has been exhausted, which in turn means all
subsequent searches will return no matches.

This occurs precisely when the start position of this search is greater
than the end position of the search.

# Example

```
use aho_corasick::Input;

let mut input = Input::new("foobar");
assert!(!input.is_done());
input.set_start(6);
assert!(!input.is_done());
input.set_start(7);
assert!(input.is_done());
```

```rust
fn is_done(self: &Self) -> bool
```



## aho_corasick::util::search::Input::new

*Function*

Create a new search configuration for the given haystack.

```rust
fn new<H>(haystack: &'h H) -> Input<'h>
```



## aho_corasick::util::search::Input::range

*Function*

Like `Input::span`, but accepts any range instead.

The default range is the entire haystack.

Note that [`Input::span`] overrides this method and vice versa.

# Panics

This routine will panic if the given range could not be converted
to a valid [`Range`]. For example, this would panic when given
`0..=usize::MAX` since it cannot be represented using a half-open
interval in terms of `usize`.

This routine also panics if the given range does not correspond to
valid bounds in the haystack or the termination of a search.

# Example

```
use aho_corasick::Input;

let input = Input::new("foobar");
assert_eq!(0..6, input.get_range());

let input = Input::new("foobar").range(2..=4);
assert_eq!(2..5, input.get_range());
```

```rust
fn range<R>(self: Self, range: R) -> Input<'h>
```



## aho_corasick::util::search::Input::span

*Function*

Set the span for this search.

This routine is generic over how a span is provided. While
a [`Span`] may be given directly, one may also provide a
`std::ops::Range<usize>`. To provide anything supported by range
syntax, use the [`Input::range`] method.

The default span is the entire haystack.

Note that [`Input::range`] overrides this method and vice versa.

# Panics

This panics if the given span does not correspond to valid bounds in
the haystack or the termination of a search.

# Example

This example shows how the span of the search can impact whether a
match is reported or not.

```
use aho_corasick::{AhoCorasick, Input, MatchKind};

let patterns = &["b", "abcd", "abc"];
let haystack = "abcd";

let ac = AhoCorasick::builder()
    .match_kind(MatchKind::LeftmostFirst)
    .build(patterns)
    .unwrap();
let input = Input::new(haystack).span(0..3);
let mat = ac.try_find(input)?.expect("should have a match");
// Without the span stopping the search early, 'abcd' would be reported
// because it is the correct leftmost-first match.
assert_eq!("abc", &haystack[mat.span()]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn span<S>(self: Self, span: S) -> Input<'h>
```



