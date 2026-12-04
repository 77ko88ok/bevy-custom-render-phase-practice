**regex_automata > hybrid > regex > Cache**

# Module: hybrid::regex::Cache

## Contents

**Functions**

- [`as_parts_mut`](#as_parts_mut) - Return mutable references to the forward and reverse caches,
- [`reset`](#reset) - Reset this cache such that it can be used for searching with the given

---

## regex_automata::hybrid::regex::Cache::as_parts_mut

*Function*

Return mutable references to the forward and reverse caches,
respectively.

```rust
fn as_parts_mut(self: & mut Self) -> (& mut dfa::Cache, & mut dfa::Cache)
```



## regex_automata::hybrid::regex::Cache::reset

*Function*

Reset this cache such that it can be used for searching with the given
`Regex` (and only that `Regex`).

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
cache.reset(&re2);
assert_eq!(
    Some(Match::must(0, 0..3)),
    re2.find(&mut cache, "☃"),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn reset(self: & mut Self, re: &Regex)
```



