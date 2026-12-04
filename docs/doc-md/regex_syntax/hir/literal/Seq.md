**regex_syntax > hir > literal > Seq**

# Module: hir::literal::Seq

## Contents

**Functions**

- [`cross_forward`](#cross_forward) - Modify this sequence to contain the cross product between it and the
- [`dedup`](#dedup) - Deduplicate adjacent equivalent literals in this sequence.
- [`optimize_for_prefix_by_preference`](#optimize_for_prefix_by_preference) - Optimizes this seq while treating its literals as prefixes and
- [`optimize_for_suffix_by_preference`](#optimize_for_suffix_by_preference) - Optimizes this seq while treating its literals as suffixes and
- [`union`](#union) - Unions the `other` sequence into this one.

---

## regex_syntax::hir::literal::Seq::cross_forward

*Function*

Modify this sequence to contain the cross product between it and the
sequence given.

The cross product only considers literals in this sequence that are
exact. That is, inexact literals are not extended.

The literals are always drained from `other`, even if none are used.
This permits callers to reuse the sequence allocation elsewhere.

If this sequence is infinite, then this is a no-op, regardless of what
`other` contains (and in this case, the literals are still drained from
`other`). If `other` is infinite and this sequence is finite, then this
is a no-op, unless this sequence contains a zero-length literal. In
which case, the infiniteness of `other` infects this sequence, and this
sequence is itself made infinite.

Like [`Seq::union`], this may attempt to deduplicate literals. See
[`Seq::dedup`] for how deduplication deals with exact and inexact
literals.

# Example

This example shows basic usage and how exact and inexact literals
interact.

```
use regex_syntax::hir::literal::{Literal, Seq};

let mut seq1 = Seq::from_iter([
    Literal::exact("foo"),
    Literal::inexact("bar"),
]);
let mut seq2 = Seq::from_iter([
    Literal::inexact("quux"),
    Literal::exact("baz"),
]);
seq1.cross_forward(&mut seq2);

// The literals are pulled out of seq2.
assert_eq!(Some(0), seq2.len());

let expected = Seq::from_iter([
    Literal::inexact("fooquux"),
    Literal::exact("foobaz"),
    Literal::inexact("bar"),
]);
assert_eq!(expected, seq1);
```

This example shows the behavior of when `other` is an infinite
sequence.

```
use regex_syntax::hir::literal::{Literal, Seq};

let mut seq1 = Seq::from_iter([
    Literal::exact("foo"),
    Literal::inexact("bar"),
]);
let mut seq2 = Seq::infinite();
seq1.cross_forward(&mut seq2);

// When seq2 is infinite, cross product doesn't add anything, but
// ensures all members of seq1 are inexact.
let expected = Seq::from_iter([
    Literal::inexact("foo"),
    Literal::inexact("bar"),
]);
assert_eq!(expected, seq1);
```

This example is like the one above, but shows what happens when this
sequence contains an empty string. In this case, an infinite `other`
sequence infects this sequence (because the empty string means that
there are no finite prefixes):

```
use regex_syntax::hir::literal::{Literal, Seq};

let mut seq1 = Seq::from_iter([
    Literal::exact("foo"),
    Literal::exact(""), // inexact provokes same behavior
    Literal::inexact("bar"),
]);
let mut seq2 = Seq::infinite();
seq1.cross_forward(&mut seq2);

// seq1 is now infinite!
assert!(!seq1.is_finite());
```

This example shows the behavior of this sequence is infinite.

```
use regex_syntax::hir::literal::{Literal, Seq};

let mut seq1 = Seq::infinite();
let mut seq2 = Seq::from_iter([
    Literal::exact("foo"),
    Literal::inexact("bar"),
]);
seq1.cross_forward(&mut seq2);

// seq1 remains unchanged.
assert!(!seq1.is_finite());
// Even though the literals in seq2 weren't used, it was still drained.
assert_eq!(Some(0), seq2.len());
```

```rust
fn cross_forward(self: & mut Self, other: & mut Seq)
```



## regex_syntax::hir::literal::Seq::dedup

*Function*

Deduplicate adjacent equivalent literals in this sequence.

If adjacent literals are equivalent strings but one is exact and the
other inexact, the inexact literal is kept and the exact one is
removed.

Deduping an infinite sequence is a no-op.

# Example

This example shows how literals that are duplicate byte strings but
are not equivalent with respect to exactness are resolved.

```
use regex_syntax::hir::literal::{Literal, Seq};

let mut seq = Seq::from_iter([
    Literal::exact("foo"),
    Literal::inexact("foo"),
]);
seq.dedup();

assert_eq!(Seq::from_iter([Literal::inexact("foo")]), seq);
```

```rust
fn dedup(self: & mut Self)
```



## regex_syntax::hir::literal::Seq::optimize_for_prefix_by_preference

*Function*

Optimizes this seq while treating its literals as prefixes and
respecting the preference order of its literals.

The specific way "optimization" works is meant to be an implementation
detail, as it essentially represents a set of heuristics. The goal
that optimization tries to accomplish is to make the literals in this
set reflect inputs that will result in a more effective prefilter.
Principally by reducing the false positive rate of candidates found by
the literals in this sequence. That is, when a match of a literal is
found, we would like it to be a strong predictor of the overall match
of the regex. If it isn't, then much time will be spent starting and
stopping the prefilter search and attempting to confirm the match only
to have it fail.

Some of those heuristics might be:

* Identifying a common prefix from a larger sequence of literals, and
shrinking the sequence down to that single common prefix.
* Rejecting the sequence entirely if it is believed to result in very
high false positive rate. When this happens, the sequence is made
infinite.
* Shrinking the sequence to a smaller number of literals representing
prefixes, but not shrinking it so much as to make literals too short.
(A sequence with very short literals, of 1 or 2 bytes, will typically
result in a higher false positive rate.)

Optimization should only be run once extraction is complete. Namely,
optimization may make assumptions that do not compose with other
operations in the middle of extraction. For example, optimization will
reduce `[E(sam), E(samwise)]` to `[E(sam)]`, but such a transformation
is only valid if no other extraction will occur. If other extraction
may occur, then the correct transformation would be to `[I(sam)]`.

The [`Seq::optimize_for_suffix_by_preference`] does the same thing, but
for suffixes.

# Example

This shows how optimization might transform a sequence. Note that
the specific behavior is not a documented guarantee. The heuristics
used are an implementation detail and may change over time in semver
compatible releases.

```
use regex_syntax::hir::literal::{Seq, Literal};

let mut seq = Seq::new(&[
    "samantha",
    "sam",
    "samwise",
    "frodo",
]);
seq.optimize_for_prefix_by_preference();
assert_eq!(Seq::from_iter([
    Literal::exact("samantha"),
    // Kept exact even though 'samwise' got pruned
    // because optimization assumes literal extraction
    // has finished.
    Literal::exact("sam"),
    Literal::exact("frodo"),
]), seq);
```

# Example: optimization may make the sequence infinite

If the heuristics deem that the sequence could cause a very high false
positive rate, then it may make the sequence infinite, effectively
disabling its use as a prefilter.

```
use regex_syntax::hir::literal::{Seq, Literal};

let mut seq = Seq::new(&[
    "samantha",
    // An empty string matches at every position,
    // thus rendering the prefilter completely
    // ineffective.
    "",
    "sam",
    "samwise",
    "frodo",
]);
seq.optimize_for_prefix_by_preference();
assert!(!seq.is_finite());
```

Do note that just because there is a `" "` in the sequence, that
doesn't mean the sequence will always be made infinite after it is
optimized. Namely, if the sequence is considered exact (any match
corresponds to an overall match of the original regex), then any match
is an overall match, and so the false positive rate is always `0`.

To demonstrate this, we remove `samwise` from our sequence. This
results in no optimization happening and all literals remain exact.
Thus the entire sequence is exact, and it is kept as-is, even though
one is an ASCII space:

```
use regex_syntax::hir::literal::{Seq, Literal};

let mut seq = Seq::new(&[
    "samantha",
    " ",
    "sam",
    "frodo",
]);
seq.optimize_for_prefix_by_preference();
assert!(seq.is_finite());
```

```rust
fn optimize_for_prefix_by_preference(self: & mut Self)
```



## regex_syntax::hir::literal::Seq::optimize_for_suffix_by_preference

*Function*

Optimizes this seq while treating its literals as suffixes and
respecting the preference order of its literals.

Optimization should only be run once extraction is complete.

The [`Seq::optimize_for_prefix_by_preference`] does the same thing, but
for prefixes. See its documentation for more explanation.

```rust
fn optimize_for_suffix_by_preference(self: & mut Self)
```



## regex_syntax::hir::literal::Seq::union

*Function*

Unions the `other` sequence into this one.

The literals are always drained out of the given `other` sequence,
even if they are being unioned into an infinite sequence. This permits
the caller to reuse the `other` sequence in another context.

Some literal deduping may be performed. If any deduping happens,
any leftmost-first or "preference" order match semantics will be
preserved.

# Example

This example shows basic usage.

```
use regex_syntax::hir::literal::Seq;

let mut seq1 = Seq::new(&["foo", "bar"]);
let mut seq2 = Seq::new(&["bar", "quux", "foo"]);
seq1.union(&mut seq2);

// The literals are pulled out of seq2.
assert_eq!(Some(0), seq2.len());

// Adjacent literals are deduped, but non-adjacent literals may not be.
assert_eq!(Seq::new(&["foo", "bar", "quux", "foo"]), seq1);
```

This example shows that literals are drained from `other` even when
they aren't necessarily used.

```
use regex_syntax::hir::literal::Seq;

let mut seq1 = Seq::infinite();
// Infinite sequences have no finite length.
assert_eq!(None, seq1.len());

let mut seq2 = Seq::new(&["bar", "quux", "foo"]);
seq1.union(&mut seq2);

// seq1 is still infinite and seq2 has been drained.
assert_eq!(None, seq1.len());
assert_eq!(Some(0), seq2.len());
```

```rust
fn union(self: & mut Self, other: & mut Seq)
```



