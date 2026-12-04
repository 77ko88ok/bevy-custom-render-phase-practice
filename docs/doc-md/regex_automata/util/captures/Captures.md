**regex_automata > util > captures > Captures**

# Module: util::captures::Captures

## Contents

**Functions**

- [`all`](#all) - Create new storage for the offsets of all matching capturing groups.
- [`empty`](#empty) - Create new storage for only tracking which pattern matched. No offsets
- [`extract`](#extract) - This is a convenience routine for extracting the substrings
- [`extract_bytes`](#extract_bytes) - This is a convenience routine for extracting the substrings
- [`get_group`](#get_group) - Returns the span of a capturing group match corresponding to the group
- [`get_match`](#get_match) - Returns the pattern ID and the span of the match, if one occurred.
- [`group_len`](#group_len) - Return the total number of capturing groups for the matching pattern.
- [`iter`](#iter) - Returns an iterator of possible spans for every capturing group in the
- [`matches`](#matches) - Create new storage for only the full match spans of a pattern. This
- [`set_pattern`](#set_pattern) - Set the pattern on this `Captures` value.
- [`slots`](#slots) - Returns the underlying slots, where each slot stores a single offset.

---

## regex_automata::util::captures::Captures::all

*Function*

Create new storage for the offsets of all matching capturing groups.

This routine provides the most information for matches---namely, the
spans of matching capturing groups---but also requires the regex search
routines to do the most work.

It is unspecified behavior to use the returned `Captures` value in a
search with a `GroupInfo` other than the one that is provided to this
constructor.

# Example

This example shows that all capturing groups---but only ones that
participated in a match---are available to query after a match has
been found:

```
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::captures::Captures,
    Span, Match,
};

let re = PikeVM::new(
    r"^(?:(?P<lower>[a-z]+)|(?P<upper>[A-Z]+))(?P<digits>[0-9]+)$",
)?;
let mut cache = re.create_cache();
let mut caps = Captures::all(re.get_nfa().group_info().clone());

re.captures(&mut cache, "ABC123", &mut caps);
assert!(caps.is_match());
assert_eq!(Some(Match::must(0, 0..6)), caps.get_match());
// The 'lower' group didn't match, so it won't have any offsets.
assert_eq!(None, caps.get_group_by_name("lower"));
assert_eq!(Some(Span::from(0..3)), caps.get_group_by_name("upper"));
assert_eq!(Some(Span::from(3..6)), caps.get_group_by_name("digits"));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn all(group_info: GroupInfo) -> Captures
```



## regex_automata::util::captures::Captures::empty

*Function*

Create new storage for only tracking which pattern matched. No offsets
are stored at all.

It is unspecified behavior to use the returned `Captures` value in a
search with a `GroupInfo` other than the one that is provided to this
constructor.

# Example

This example shows that only the pattern that matched can be accessed
from a `Captures` value created via this constructor.

```
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::captures::Captures,
    PatternID,
};

let re = PikeVM::new_many(&[r"[a-z]+", r"[A-Z]+"])?;
let mut cache = re.create_cache();
let mut caps = Captures::empty(re.get_nfa().group_info().clone());

re.captures(&mut cache, "aABCz", &mut caps);
assert!(caps.is_match());
assert_eq!(Some(PatternID::must(0)), caps.pattern());
// We didn't ask for any offsets, so they aren't available.
assert_eq!(None, caps.get_match());

re.captures(&mut cache, &"aABCz"[1..], &mut caps);
assert!(caps.is_match());
assert_eq!(Some(PatternID::must(1)), caps.pattern());
// We didn't ask for any offsets, so they aren't available.
assert_eq!(None, caps.get_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn empty(group_info: GroupInfo) -> Captures
```



## regex_automata::util::captures::Captures::extract

*Function*

This is a convenience routine for extracting the substrings
corresponding to matching capture groups in the given `haystack`. The
`haystack` should be the same substring used to find the match spans in
this `Captures` value.

This is identical to [`Captures::extract_bytes`], except it works with
`&str` instead of `&[u8]`.

# Panics

This panics if the number of explicit matching groups in this
`Captures` value is less than `N`. This also panics if this `Captures`
value does not correspond to a match.

Note that this does *not* panic if the number of explicit matching
groups is bigger than `N`. In that case, only the first `N` matching
groups are extracted.

# Example

```
use regex_automata::nfa::thompson::pikevm::PikeVM;

let re = PikeVM::new(r"([0-9]{4})-([0-9]{2})-([0-9]{2})")?;
let mut cache = re.create_cache();
let mut caps = re.create_captures();

let hay = "On 2010-03-14, I became a Tennessee lamb.";
re.captures(&mut cache, hay, &mut caps);
assert!(caps.is_match());
let (full, [year, month, day]) = caps.extract(hay);
assert_eq!("2010-03-14", full);
assert_eq!("2010", year);
assert_eq!("03", month);
assert_eq!("14", day);

// We can also ask for fewer than all capture groups.
let (full, [year]) = caps.extract(hay);
assert_eq!("2010-03-14", full);
assert_eq!("2010", year);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn extract<'h, const N>(self: &Self, haystack: &'h str) -> (&'h str, [&'h str; N])
```



## regex_automata::util::captures::Captures::extract_bytes

*Function*

This is a convenience routine for extracting the substrings
corresponding to matching capture groups in the given `haystack`. The
`haystack` should be the same substring used to find the match spans in
this `Captures` value.

This is identical to [`Captures::extract`], except it works with
`&[u8]` instead of `&str`.

# Panics

This panics if the number of explicit matching groups in this
`Captures` value is less than `N`. This also panics if this `Captures`
value does not correspond to a match.

Note that this does *not* panic if the number of explicit matching
groups is bigger than `N`. In that case, only the first `N` matching
groups are extracted.

# Example

```
use regex_automata::nfa::thompson::pikevm::PikeVM;

let re = PikeVM::new(r"([0-9]{4})-([0-9]{2})-([0-9]{2})")?;
let mut cache = re.create_cache();
let mut caps = re.create_captures();

let hay = b"On 2010-03-14, I became a Tennessee lamb.";
re.captures(&mut cache, hay, &mut caps);
assert!(caps.is_match());
let (full, [year, month, day]) = caps.extract_bytes(hay);
assert_eq!(b"2010-03-14", full);
assert_eq!(b"2010", year);
assert_eq!(b"03", month);
assert_eq!(b"14", day);

// We can also ask for fewer than all capture groups.
let (full, [year]) = caps.extract_bytes(hay);
assert_eq!(b"2010-03-14", full);
assert_eq!(b"2010", year);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn extract_bytes<'h, const N>(self: &Self, haystack: &'h [u8]) -> (&'h [u8], [&'h [u8]; N])
```



## regex_automata::util::captures::Captures::get_group

*Function*

Returns the span of a capturing group match corresponding to the group
index given, only if both the overall pattern matched and the capturing
group participated in that match.

This returns `None` if `index` is invalid. `index` is valid if and only
if it's less than [`Captures::group_len`] for the matching pattern.

This always returns `None` when `Captures` was created with
[`Captures::empty`], even if a match was found. This also always
returns `None` for any `index > 0` when `Captures` was created with
[`Captures::matches`].

If this routine returns a non-`None` value, then `is_match` is
guaranteed to return `true`, `pattern` is guaranteed to return a
non-`None` value and `get_match` is guaranteed to return a non-`None`
value.

By convention, the 0th capture group will always return the same
span as the span returned by `get_match`. This is because the 0th
capture group always corresponds to the entirety of the pattern's
match. (It is similarly always unnamed because it is implicit.) This
isn't necessarily true of all regex engines. For example, one can
hand-compile a [`thompson::NFA`](crate::nfa::thompson::NFA) via a
[`thompson::Builder`](crate::nfa::thompson::Builder), which isn't
technically forced to make the 0th capturing group always correspond to
the entire match.

# Example

This example shows how to get the capturing groups, by index, from a
match:

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{nfa::thompson::pikevm::PikeVM, Span, Match};

let re = PikeVM::new(r"^(?P<first>\pL+)\s+(?P<last>\pL+)$")?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "Bruce Springsteen", &mut caps);
assert_eq!(Some(Match::must(0, 0..17)), caps.get_match());
assert_eq!(Some(Span::from(0..5)), caps.get_group(1));
assert_eq!(Some(Span::from(6..17)), caps.get_group(2));
// Looking for a non-existent capturing group will return None:
assert_eq!(None, caps.get_group(3));
# // literals are too big for 32-bit usize: #1039
# #[cfg(target_pointer_width = "64")]
assert_eq!(None, caps.get_group(9944060567225171988));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn get_group(self: &Self, index: usize) -> Option<Span>
```



## regex_automata::util::captures::Captures::get_match

*Function*

Returns the pattern ID and the span of the match, if one occurred.

This always returns `None` when `Captures` was created with
[`Captures::empty`], even if a match was found.

If this routine returns a non-`None` value, then `is_match` is
guaranteed to return `true` and `pattern` is also guaranteed to return
a non-`None` value.

# Example

This example shows how to get the full match from a search:

```
use regex_automata::{nfa::thompson::pikevm::PikeVM, Match};

let re = PikeVM::new_many(&[r"[a-z]+", r"[A-Z]+"])?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "ABC", &mut caps);
assert_eq!(Some(Match::must(1, 0..3)), caps.get_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn get_match(self: &Self) -> Option<Match>
```



## regex_automata::util::captures::Captures::group_len

*Function*

Return the total number of capturing groups for the matching pattern.

If this `Captures` value does not correspond to a match, then this
always returns `0`.

This always returns the same number of elements yielded by
[`Captures::iter`]. That is, the number includes capturing groups even
if they don't participate in the match.

# Example

This example shows how to count the total number of capturing groups
associated with a pattern. Notice that it includes groups that did not
participate in a match (just like `Captures::iter` does).

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::nfa::thompson::pikevm::PikeVM;

let re = PikeVM::new(
    // Matches first/last names, with an optional middle name.
    r"^(?P<first>\pL+)\s+(?:(?P<middle>\pL+)\s+)?(?P<last>\pL+)$",
)?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "Harry Potter", &mut caps);
assert_eq!(4, caps.group_len());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn group_len(self: &Self) -> usize
```



## regex_automata::util::captures::Captures::iter

*Function*

Returns an iterator of possible spans for every capturing group in the
matching pattern.

If this `Captures` value does not correspond to a match, then the
iterator returned yields no elements.

Note that the iterator returned yields elements of type `Option<Span>`.
A span is present if and only if it corresponds to a capturing group
that participated in a match.

# Example

This example shows how to collect all capturing groups:

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{nfa::thompson::pikevm::PikeVM, Span};

let re = PikeVM::new(
    // Matches first/last names, with an optional middle name.
    r"^(?P<first>\pL+)\s+(?:(?P<middle>\pL+)\s+)?(?P<last>\pL+)$",
)?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "Harry James Potter", &mut caps);
assert!(caps.is_match());
let groups: Vec<Option<Span>> = caps.iter().collect();
assert_eq!(groups, vec![
    Some(Span::from(0..18)),
    Some(Span::from(0..5)),
    Some(Span::from(6..11)),
    Some(Span::from(12..18)),
]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

This example uses the same regex as the previous example, but with a
haystack that omits the middle name. This results in a capturing group
that is present in the elements yielded by the iterator but without a
match:

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{nfa::thompson::pikevm::PikeVM, Span};

let re = PikeVM::new(
    // Matches first/last names, with an optional middle name.
    r"^(?P<first>\pL+)\s+(?:(?P<middle>\pL+)\s+)?(?P<last>\pL+)$",
)?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "Harry Potter", &mut caps);
assert!(caps.is_match());
let groups: Vec<Option<Span>> = caps.iter().collect();
assert_eq!(groups, vec![
    Some(Span::from(0..12)),
    Some(Span::from(0..5)),
    None,
    Some(Span::from(6..12)),
]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn iter(self: &Self) -> CapturesPatternIter
```



## regex_automata::util::captures::Captures::matches

*Function*

Create new storage for only the full match spans of a pattern. This
does not include any capturing group offsets.

It is unspecified behavior to use the returned `Captures` value in a
search with a `GroupInfo` other than the one that is provided to this
constructor.

# Example

This example shows that only overall match offsets are reported when
this constructor is used. Accessing any capturing groups other than
the 0th will always return `None`.

```
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::captures::Captures,
    Match,
};

let re = PikeVM::new(
    r"^(?:(?P<lower>[a-z]+)|(?P<upper>[A-Z]+))(?P<digits>[0-9]+)$",
)?;
let mut cache = re.create_cache();
let mut caps = Captures::matches(re.get_nfa().group_info().clone());

re.captures(&mut cache, "ABC123", &mut caps);
assert!(caps.is_match());
assert_eq!(Some(Match::must(0, 0..6)), caps.get_match());
// We didn't ask for capturing group offsets, so they aren't available.
assert_eq!(None, caps.get_group_by_name("lower"));
assert_eq!(None, caps.get_group_by_name("upper"));
assert_eq!(None, caps.get_group_by_name("digits"));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn matches(group_info: GroupInfo) -> Captures
```



## regex_automata::util::captures::Captures::set_pattern

*Function*

Set the pattern on this `Captures` value.

When the pattern ID is `None`, then this `Captures` value does not
correspond to a match (`is_match` will return `false`). Otherwise, it
corresponds to a match.

This is useful in search implementations where you might want to
initially call `set_pattern(None)` in order to avoid the cost of
calling `clear()` if it turns out to not be necessary.

# Example

This example shows that `set_pattern` merely overwrites the pattern ID.
It does not actually change the underlying slot values.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::nfa::thompson::pikevm::PikeVM;

let re = PikeVM::new(r"^(?P<first>\pL+)\s+(?P<last>\pL+)$")?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "Bruce Springsteen", &mut caps);
assert!(caps.is_match());
assert!(caps.pattern().is_some());
let slots: Vec<Option<usize>> =
    caps.slots().iter().map(|s| s.map(|x| x.get())).collect();
// Note that the following ordering is considered an API guarantee.
assert_eq!(slots, vec![
    Some(0),
    Some(17),
    Some(0),
    Some(5),
    Some(6),
    Some(17),
]);

// Now set the pattern to None. Note that the slot values remain.
caps.set_pattern(None);
assert!(!caps.is_match());
assert!(!caps.pattern().is_some());
let slots: Vec<Option<usize>> =
    caps.slots().iter().map(|s| s.map(|x| x.get())).collect();
// Note that the following ordering is considered an API guarantee.
assert_eq!(slots, vec![
    Some(0),
    Some(17),
    Some(0),
    Some(5),
    Some(6),
    Some(17),
]);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn set_pattern(self: & mut Self, pid: Option<PatternID>)
```



## regex_automata::util::captures::Captures::slots

*Function*

Returns the underlying slots, where each slot stores a single offset.

Every matching capturing group generally corresponds to two slots: one
slot for the starting position and another for the ending position.
Typically, either both are present or neither are. (The weasel word
"typically" is used here because it really depends on the regex engine
implementation. Every sensible regex engine likely adheres to this
invariant, and every regex engine in this crate is sensible.)

Generally speaking, callers should prefer to use higher level routines
like [`Captures::get_match`] or [`Captures::get_group`].

An important note here is that a regex engine may not reset all of the
slots to `None` values when no match occurs, or even when a match of
a different pattern occurs. But this depends on how the regex engine
implementation deals with slots.

# Example

This example shows how to get the underlying slots from a regex match.

```
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::primitives::{PatternID, NonMaxUsize},
};

let re = PikeVM::new_many(&[
    r"[a-z]+",
    r"[0-9]+",
])?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

re.captures(&mut cache, "123", &mut caps);
assert_eq!(Some(PatternID::must(1)), caps.pattern());
// Note that the only guarantee we have here is that slots 2 and 3
// are set to correct values. The contents of the first two slots are
// unspecified since the 0th pattern did not match.
let expected = &[
    None,
    None,
    NonMaxUsize::new(0),
    NonMaxUsize::new(3),
];
assert_eq!(expected, caps.slots());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn slots(self: &Self) -> &[Option<NonMaxUsize>]
```



