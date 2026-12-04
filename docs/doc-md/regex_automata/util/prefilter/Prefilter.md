**regex_automata > util > prefilter > Prefilter**

# Module: util::prefilter::Prefilter

## Contents

**Functions**

- [`from_hir_prefix`](#from_hir_prefix) - This attempts to extract prefixes from the given `Hir` expression for
- [`from_hirs_prefix`](#from_hirs_prefix) - This attempts to extract prefixes from the given `Hir` expressions for
- [`new`](#new) - Create a new prefilter from a sequence of needles and a corresponding

---

## regex_automata::util::prefilter::Prefilter::from_hir_prefix

*Function*

This attempts to extract prefixes from the given `Hir` expression for
the given match semantics, and if possible, builds a prefilter for
them.

# Example

This example shows how to build a prefilter directly from an [`Hir`]
expression, and use to find an occurrence of a prefix from the regex
pattern.

```
use regex_automata::{
    util::{prefilter::Prefilter, syntax},
    MatchKind, Span,
};

let hir = syntax::parse(r"(Bruce|Patti) \w+")?;
let pre = Prefilter::from_hir_prefix(MatchKind::LeftmostFirst, &hir)
    .expect("a prefilter");
let hay = "Hello Patti Scialfa!";
assert_eq!(
    Some(Span::from(6..12)),
    pre.find(hay.as_bytes(), Span::from(0..hay.len())),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn from_hir_prefix(kind: MatchKind, hir: &Hir) -> Option<Prefilter>
```



## regex_automata::util::prefilter::Prefilter::from_hirs_prefix

*Function*

This attempts to extract prefixes from the given `Hir` expressions for
the given match semantics, and if possible, builds a prefilter for
them.

Note that as of now, prefilters throw away information about which
pattern each literal comes from. In other words, when a prefilter finds
a match, there's no way to know which pattern (or patterns) it came
from. Therefore, in order to confirm a match, you'll have to check all
of the patterns by running the full regex engine.

# Example

This example shows how to build a prefilter directly from multiple
`Hir` expressions expression, and use it to find an occurrence of a
prefix from the regex patterns.

```
use regex_automata::{
    util::{prefilter::Prefilter, syntax},
    MatchKind, Span,
};

let hirs = syntax::parse_many(&[
    r"(Bruce|Patti) \w+",
    r"Mrs?\. Doubtfire",
])?;
let pre = Prefilter::from_hirs_prefix(MatchKind::LeftmostFirst, &hirs)
    .expect("a prefilter");
let hay = "Hello Mrs. Doubtfire";
assert_eq!(
    Some(Span::from(6..20)),
    pre.find(hay.as_bytes(), Span::from(0..hay.len())),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn from_hirs_prefix<H>(kind: MatchKind, hirs: &[H]) -> Option<Prefilter>
```



## regex_automata::util::prefilter::Prefilter::new

*Function*

Create a new prefilter from a sequence of needles and a corresponding
match semantics.

This may return `None` for a variety of reasons, for example, if
a suitable prefilter could not be constructed. That might occur
if they are unavailable (e.g., the `perf-literal-substring` and
`perf-literal-multisubstring` features aren't enabled), or it might
occur because of heuristics or other artifacts of how the prefilter
works.

Note that if you have an [`Hir`] expression, it may be more convenient
to use [`Prefilter::from_hir_prefix`]. It will automatically handle the
task of extracting prefix literals for you.

# Example

This example shows how match semantics can impact the matching
algorithm used by the prefilter. For this reason, it is important to
ensure that the match semantics given here are consistent with the
match semantics intended for the regular expression that the literals
were extracted from.

```
use regex_automata::{
    util::{prefilter::Prefilter, syntax},
    MatchKind, Span,
};

let hay = "Hello samwise";

// With leftmost-first, we find 'samwise' here because it comes
// before 'sam' in the sequence we give it..
let pre = Prefilter::new(MatchKind::LeftmostFirst, &["samwise", "sam"])
    .expect("a prefilter");
assert_eq!(
    Some(Span::from(6..13)),
    pre.find(hay.as_bytes(), Span::from(0..hay.len())),
);
// Still with leftmost-first but with the literals reverse, now 'sam'
// will match instead!
let pre = Prefilter::new(MatchKind::LeftmostFirst, &["sam", "samwise"])
    .expect("a prefilter");
assert_eq!(
    Some(Span::from(6..9)),
    pre.find(hay.as_bytes(), Span::from(0..hay.len())),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn new<B>(kind: MatchKind, needles: &[B]) -> Option<Prefilter>
```



