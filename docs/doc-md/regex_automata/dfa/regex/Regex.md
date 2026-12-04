**regex_automata > dfa > regex > Regex**

# Module: dfa::regex::Regex

## Contents

**Functions**

- [`find`](#find) - Returns the start and end offset of the leftmost match. If no match
- [`find_iter`](#find_iter) - Returns an iterator over all non-overlapping leftmost matches in the
- [`try_search`](#try_search) - Returns the start and end offset of the leftmost match. If no match

---

## regex_automata::dfa::regex::Regex::find

*Function*

Returns the start and end offset of the leftmost match. If no match
exists, then `None` is returned.

# Panics

This routine panics if the search could not complete. This can occur
in a number of circumstances:

* The configuration of the DFA may permit it to "quit" the search.
For example, setting quit bytes or enabling heuristic support for
Unicode word boundaries. The default configuration does not enable any
option that could result in the DFA quitting.
* When the provided `Input` configuration is not supported. For
example, by providing an unsupported anchor mode.

When a search panics, callers cannot know whether a match exists or
not.

Use [`Regex::try_search`] if you want to handle these error conditions.

# Example

```
use regex_automata::{Match, dfa::regex::Regex};

// Greediness is applied appropriately.
let re = Regex::new("foo[0-9]+")?;
assert_eq!(Some(Match::must(0, 3..11)), re.find("zzzfoo12345zzz"));

// Even though a match is found after reading the first byte (`a`),
// the default leftmost-first match semantics demand that we find the
// earliest match that prefers earlier parts of the pattern over latter
// parts.
let re = Regex::new("abc|a")?;
assert_eq!(Some(Match::must(0, 0..3)), re.find("abc"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn find<'h, I>(self: &Self, input: I) -> Option<Match>
```



## regex_automata::dfa::regex::Regex::find_iter

*Function*

Returns an iterator over all non-overlapping leftmost matches in the
given bytes. If no match exists, then the iterator yields no elements.

This corresponds to the "standard" regex search iterator.

# Panics

If the search returns an error during iteration, then iteration
panics. See [`Regex::find`] for the panic conditions.

Use [`Regex::try_search`] with
[`util::iter::Searcher`](crate::util::iter::Searcher) if you want to
handle these error conditions.

# Example

```
use regex_automata::{Match, dfa::regex::Regex};

let re = Regex::new("foo[0-9]+")?;
let text = "foo1 foo12 foo123";
let matches: Vec<Match> = re.find_iter(text).collect();
assert_eq!(matches, vec![
    Match::must(0, 0..4),
    Match::must(0, 5..10),
    Match::must(0, 11..17),
]);
# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn find_iter<'r, 'h, I>(self: &'r Self, input: I) -> FindMatches<'r, 'h, A>
```



## regex_automata::dfa::regex::Regex::try_search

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
in the following circumstances:

* The configuration of the DFA may permit it to "quit" the search.
For example, setting quit bytes or enabling heuristic support for
Unicode word boundaries. The default configuration does not enable any
option that could result in the DFA quitting.
* When the provided `Input` configuration is not supported. For
example, by providing an unsupported anchor mode.

When a search returns an error, callers cannot know whether a match
exists or not.

```rust
fn try_search(self: &Self, input: &Input) -> Result<Option<Match>, MatchError>
```



