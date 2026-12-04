**regex_automata > hybrid > regex > Regex**

# Module: hybrid::regex::Regex

## Contents

**Functions**

- [`create_cache`](#create_cache) - Create a new cache for this `Regex`.
- [`find`](#find) - Returns the start and end offset of the leftmost match. If no match
- [`find_iter`](#find_iter) - Returns an iterator over all non-overlapping leftmost matches in the
- [`forward`](#forward) - Return the underlying lazy DFA responsible for forward matching.
- [`reset_cache`](#reset_cache) - Reset the given cache such that it can be used for searching with the
- [`reverse`](#reverse) - Return the underlying lazy DFA responsible for reverse matching.
- [`try_search`](#try_search) - Returns the start and end offset of the leftmost match. If no match

---

## regex_automata::hybrid::regex::Regex::create_cache

*Function*

Create a new cache for this `Regex`.

The cache returned should only be used for searches for this
`Regex`. If you want to reuse the cache for another `Regex`, then
you must call [`Cache::reset`] with that `Regex` (or, equivalently,
[`Regex::reset_cache`]).

```rust
fn create_cache(self: &Self) -> Cache
```



## regex_automata::hybrid::regex::Regex::find

*Function*

Returns the start and end offset of the leftmost match. If no match
exists, then `None` is returned.

# Panics

This routine panics if the search could not complete. This can occur
in a number of circumstances:

* The configuration of the lazy DFA may permit it to "quit" the search.
For example, setting quit bytes or enabling heuristic support for
Unicode word boundaries. The default configuration does not enable any
option that could result in the lazy DFA quitting.
* The configuration of the lazy DFA may also permit it to "give up"
on a search if it makes ineffective use of its transition table
cache. The default configuration does not enable this by default,
although it is typically a good idea to.
* When the provided `Input` configuration is not supported. For
example, by providing an unsupported anchor mode.

When a search panics, callers cannot know whether a match exists or
not.

Use [`Regex::try_search`] if you want to handle these error conditions.

# Example

```
use regex_automata::{Match, hybrid::regex::Regex};

let re = Regex::new("foo[0-9]+")?;
let mut cache = re.create_cache();
assert_eq!(
    Some(Match::must(0, 3..11)),
    re.find(&mut cache, "zzzfoo12345zzz"),
);

// Even though a match is found after reading the first byte (`a`),
// the default leftmost-first match semantics demand that we find the
// earliest match that prefers earlier parts of the pattern over latter
// parts.
let re = Regex::new("abc|a")?;
let mut cache = re.create_cache();
assert_eq!(Some(Match::must(0, 0..3)), re.find(&mut cache, "abc"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn find<'h, I>(self: &Self, cache: & mut Cache, input: I) -> Option<Match>
```



## regex_automata::hybrid::regex::Regex::find_iter

*Function*

Returns an iterator over all non-overlapping leftmost matches in the
given bytes. If no match exists, then the iterator yields no elements.

# Panics

This routine panics if the search could not complete. This can occur
in a number of circumstances:

* The configuration of the lazy DFA may permit it to "quit" the search.
For example, setting quit bytes or enabling heuristic support for
Unicode word boundaries. The default configuration does not enable any
option that could result in the lazy DFA quitting.
* The configuration of the lazy DFA may also permit it to "give up"
on a search if it makes ineffective use of its transition table
cache. The default configuration does not enable this by default,
although it is typically a good idea to.
* When the provided `Input` configuration is not supported. For
example, by providing an unsupported anchor mode.

When a search panics, callers cannot know whether a match exists or
not.

The above conditions also apply to the iterator returned as well. For
example, if the lazy DFA gives up or quits during a search using this
method, then a panic will occur during iteration.

Use [`Regex::try_search`] with [`util::iter::Searcher`](iter::Searcher)
if you want to handle these error conditions.

# Example

```
use regex_automata::{hybrid::regex::Regex, Match};

let re = Regex::new("foo[0-9]+")?;
let mut cache = re.create_cache();

let text = "foo1 foo12 foo123";
let matches: Vec<Match> = re.find_iter(&mut cache, text).collect();
assert_eq!(matches, vec![
    Match::must(0, 0..4),
    Match::must(0, 5..10),
    Match::must(0, 11..17),
]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn find_iter<'r, 'c, 'h, I>(self: &'r Self, cache: &'c  mut Cache, input: I) -> FindMatches<'r, 'c, 'h>
```



## regex_automata::hybrid::regex::Regex::forward

*Function*

Return the underlying lazy DFA responsible for forward matching.

This is useful for accessing the underlying lazy DFA and using it
directly if the situation calls for it.

```rust
fn forward(self: &Self) -> &DFA
```



## regex_automata::hybrid::regex::Regex::reset_cache

*Function*

Reset the given cache such that it can be used for searching with the
this `Regex` (and only this `Regex`).

A cache reset permits reusing memory already allocated in this cache
with a different `Regex`.

Resetting a cache sets its "clear count" to 0. This is relevant if the
`Regex` has been configured to "give up" after it has cleared the cache
a certain number of times.

# Example

This shows how to re-purpose a cache for use with a different `Regex`.

```
# if cfg!(miri) { return Ok(()); } // miri takes too long
use regex_automata::{hybrid::regex::Regex, Match};

let re1 = Regex::new(r"\w")?;
let re2 = Regex::new(r"\W")?;

let mut cache = re1.create_cache();
assert_eq!(
    Some(Match::must(0, 0..2)),
    re1.find(&mut cache, "Δ"),
);

// Using 'cache' with re2 is not allowed. It may result in panics or
// incorrect results. In order to re-purpose the cache, we must reset
// it with the Regex we'd like to use it with.
//
// Similarly, after this reset, using the cache with 're1' is also not
// allowed.
re2.reset_cache(&mut cache);
assert_eq!(
    Some(Match::must(0, 0..3)),
    re2.find(&mut cache, "☃"),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn reset_cache(self: &Self, cache: & mut Cache)
```



## regex_automata::hybrid::regex::Regex::reverse

*Function*

Return the underlying lazy DFA responsible for reverse matching.

This is useful for accessing the underlying lazy DFA and using it
directly if the situation calls for it.

```rust
fn reverse(self: &Self) -> &DFA
```



## regex_automata::hybrid::regex::Regex::try_search

*Function*

Returns the start and end offset of the leftmost match. If no match
exists, then `None` is returned.

This is like [`Regex::find`] but with two differences:

1. It is not generic over `Into<Input>` and instead accepts a
`&Input`. This permits reusing the same `Input` for multiple searches
without needing to create a new one. This _may_ help with latency.
2. It returns an error if the search could not complete where as
[`Regex::find`] will panic.

# Errors

This routine errors if the search could not complete. This can occur
in a number of circumstances:

* The configuration of the lazy DFA may permit it to "quit" the search.
For example, setting quit bytes or enabling heuristic support for
Unicode word boundaries. The default configuration does not enable any
option that could result in the lazy DFA quitting.
* The configuration of the lazy DFA may also permit it to "give up"
on a search if it makes ineffective use of its transition table
cache. The default configuration does not enable this by default,
although it is typically a good idea to.
* When the provided `Input` configuration is not supported. For
example, by providing an unsupported anchor mode.

When a search returns an error, callers cannot know whether a match
exists or not.

```rust
fn try_search(self: &Self, cache: & mut Cache, input: &Input) -> Result<Option<Match>, MatchError>
```



