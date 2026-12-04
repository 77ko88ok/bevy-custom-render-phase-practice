**regex_automata > util > iter > Searcher**

# Module: util::iter::Searcher

## Contents

**Functions**

- [`advance`](#advance) - Return the next match for an infallible search if one exists, and
- [`into_captures_iter`](#into_captures_iter) - Given a closure that executes a single search, return an iterator over
- [`into_half_matches_iter`](#into_half_matches_iter) - Given a closure that executes a single search, return an iterator over
- [`into_matches_iter`](#into_matches_iter) - Given a closure that executes a single search, return an iterator over
- [`new`](#new) - Create a new fallible non-overlapping matches iterator.

---

## regex_automata::util::iter::Searcher::advance

*Function*

Return the next match for an infallible search if one exists, and
advance to the next position.

The search is advanced even in the presence of empty matches by
forbidding empty matches from overlapping with any other match.

This is like `try_advance`, except errors are converted into panics.

# Panics

If the given closure returns an error, then this panics. This is useful
when you know your underlying regex engine has been configured to not
return an error.

# Example

This example shows how to use a `Searcher` to iterate over all matches
when using a regex based on lazy DFAs:

```
use regex_automata::{
    hybrid::regex::Regex,
    util::iter::Searcher,
    Match, Input,
};

let re = Regex::new(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")?;
let mut cache = re.create_cache();

let input = Input::new("2010-03-14 2016-10-08 2020-10-22");
let mut it = Searcher::new(input);

let expected = Some(Match::must(0, 0..10));
let got = it.advance(|input| re.try_search(&mut cache, input));
assert_eq!(expected, got);

let expected = Some(Match::must(0, 11..21));
let got = it.advance(|input| re.try_search(&mut cache, input));
assert_eq!(expected, got);

let expected = Some(Match::must(0, 22..32));
let got = it.advance(|input| re.try_search(&mut cache, input));
assert_eq!(expected, got);

let expected = None;
let got = it.advance(|input| re.try_search(&mut cache, input));
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

This example shows the same as above, but with the PikeVM. This example
is useful because it shows how to use this API even when the regex
engine doesn't directly return a `Match`.

```
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::iter::Searcher,
    Match, Input,
};

let re = PikeVM::new(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")?;
let (mut cache, mut caps) = (re.create_cache(), re.create_captures());

let input = Input::new("2010-03-14 2016-10-08 2020-10-22");
let mut it = Searcher::new(input);

let expected = Some(Match::must(0, 0..10));
let got = it.advance(|input| {
    re.search(&mut cache, input, &mut caps);
    Ok(caps.get_match())
});
// Note that if we wanted to extract capturing group spans, we could
// do that here with 'caps'.
assert_eq!(expected, got);

let expected = Some(Match::must(0, 11..21));
let got = it.advance(|input| {
    re.search(&mut cache, input, &mut caps);
    Ok(caps.get_match())
});
assert_eq!(expected, got);

let expected = Some(Match::must(0, 22..32));
let got = it.advance(|input| {
    re.search(&mut cache, input, &mut caps);
    Ok(caps.get_match())
});
assert_eq!(expected, got);

let expected = None;
let got = it.advance(|input| {
    re.search(&mut cache, input, &mut caps);
    Ok(caps.get_match())
});
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn advance<F>(self: & mut Self, finder: F) -> Option<Match>
```



## regex_automata::util::iter::Searcher::into_captures_iter

*Function*

Given a closure that executes a single search, return an iterator over
all successive non-overlapping `Captures` values.

The iterator returned yields result values. If the underlying regex
engine is configured to never return an error, consider calling
[`TryCapturesIter::infallible`] to convert errors into panics.

Unlike the other iterator constructors, this accepts an initial
`Captures` value. This `Captures` value is reused for each search, and
the iterator implementation clones it before returning it. The caller
must provide this value because the iterator is purposely ignorant
of the underlying regex engine and thus doesn't know how to create
one itself. More to the point, a `Captures` value itself has a few
different constructors, which change which kind of information is
available to query in exchange for search performance.

# Example

This example shows how to use a `Searcher` to create a proper iterator
over `Captures` values, which provides access to all capturing group
spans for each match.

```
use regex_automata::{
    nfa::thompson::pikevm::PikeVM,
    util::iter::Searcher,
    Input,
};

let re = PikeVM::new(
    r"(?P<y>[0-9]{4})-(?P<m>[0-9]{2})-(?P<d>[0-9]{2})",
)?;
let (mut cache, caps) = (re.create_cache(), re.create_captures());

let haystack = "2010-03-14 2016-10-08 2020-10-22";
let input = Input::new(haystack);
let mut it = Searcher::new(input)
    .into_captures_iter(caps, |input, caps| {
        re.search(&mut cache, input, caps);
        Ok(())
    });

let got = it.next().expect("first date")?;
let year = got.get_group_by_name("y").expect("must match");
assert_eq!("2010", &haystack[year]);

let got = it.next().expect("second date")?;
let month = got.get_group_by_name("m").expect("must match");
assert_eq!("10", &haystack[month]);

let got = it.next().expect("third date")?;
let day = got.get_group_by_name("d").expect("must match");
assert_eq!("22", &haystack[day]);

assert!(it.next().is_none());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn into_captures_iter<F>(self: Self, caps: Captures, finder: F) -> TryCapturesIter<'h, F>
```



## regex_automata::util::iter::Searcher::into_half_matches_iter

*Function*

Given a closure that executes a single search, return an iterator over
all successive non-overlapping half matches.

The iterator returned yields result values. If the underlying regex
engine is configured to never return an error, consider calling
[`TryHalfMatchesIter::infallible`] to convert errors into panics.

# Example

This example shows how to use a `Searcher` to create a proper
iterator over half matches.

```
use regex_automata::{
    hybrid::dfa::DFA,
    util::iter::Searcher,
    HalfMatch, Input,
};

let re = DFA::new(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")?;
let mut cache = re.create_cache();

let input = Input::new("2010-03-14 2016-10-08 2020-10-22");
let mut it = Searcher::new(input).into_half_matches_iter(|input| {
    re.try_search_fwd(&mut cache, input)
});

let expected = Some(Ok(HalfMatch::must(0, 10)));
assert_eq!(expected, it.next());

let expected = Some(Ok(HalfMatch::must(0, 21)));
assert_eq!(expected, it.next());

let expected = Some(Ok(HalfMatch::must(0, 32)));
assert_eq!(expected, it.next());

let expected = None;
assert_eq!(expected, it.next());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn into_half_matches_iter<F>(self: Self, finder: F) -> TryHalfMatchesIter<'h, F>
```



## regex_automata::util::iter::Searcher::into_matches_iter

*Function*

Given a closure that executes a single search, return an iterator over
all successive non-overlapping matches.

The iterator returned yields result values. If the underlying regex
engine is configured to never return an error, consider calling
[`TryMatchesIter::infallible`] to convert errors into panics.

# Example

This example shows how to use a `Searcher` to create a proper
iterator over matches.

```
use regex_automata::{
    hybrid::regex::Regex,
    util::iter::Searcher,
    Match, Input,
};

let re = Regex::new(r"[0-9]{4}-[0-9]{2}-[0-9]{2}")?;
let mut cache = re.create_cache();

let input = Input::new("2010-03-14 2016-10-08 2020-10-22");
let mut it = Searcher::new(input).into_matches_iter(|input| {
    re.try_search(&mut cache, input)
});

let expected = Some(Ok(Match::must(0, 0..10)));
assert_eq!(expected, it.next());

let expected = Some(Ok(Match::must(0, 11..21)));
assert_eq!(expected, it.next());

let expected = Some(Ok(Match::must(0, 22..32)));
assert_eq!(expected, it.next());

let expected = None;
assert_eq!(expected, it.next());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn into_matches_iter<F>(self: Self, finder: F) -> TryMatchesIter<'h, F>
```



## regex_automata::util::iter::Searcher::new

*Function*

Create a new fallible non-overlapping matches iterator.

The given `input` provides the parameters (including the haystack),
while the `finder` represents a closure that calls the underlying regex
engine. The closure may borrow any additional state that is needed,
such as a prefilter scanner.

```rust
fn new(input: Input<'h>) -> Searcher<'h>
```



