**regex_automata > util > search > Match**

# Module: util::search::Match

## Contents

**Functions**

- [`new`](#new) - Create a new match from a pattern ID and a span.

---

## regex_automata::util::search::Match::new

*Function*

Create a new match from a pattern ID and a span.

This constructor is generic over how a span is provided. While
a [`Span`] may be given directly, one may also provide a
`std::ops::Range<usize>`.

# Panics

This panics if `end < start`.

# Example

This shows how to create a match for the first pattern in a regex
object using convenient range syntax.

```
use regex_automata::{Match, PatternID};

let m = Match::new(PatternID::ZERO, 5..10);
assert_eq!(0, m.pattern().as_usize());
assert_eq!(5, m.start());
assert_eq!(10, m.end());
```

```rust
fn new<S>(pattern: PatternID, span: S) -> Match
```



