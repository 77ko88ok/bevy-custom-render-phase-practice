**matchers > Pattern**

# Module: Pattern

## Contents

**Functions**

- [`new`](#new) - Returns a new `Pattern` for the given regex, or an error if the regex
- [`new_anchored`](#new_anchored) - Returns a new `Pattern` anchored at the beginning of the input stream,

---

## matchers::Pattern::new

*Function*

Returns a new `Pattern` for the given regex, or an error if the regex
was invalid.

The returned `Pattern` will match occurances of the pattern which start
at *any* in a byte or character stream — the pattern may be preceded by
any number of non-matching characters. Essentially, it will behave as
though the regular expression started with a `.*?`, which enables a
match to appear anywhere. If this is not the desired behavior, use
[`Pattern::new_anchored`] instead.

For example:
```
use matchers::Pattern;

// This pattern matches any number of `a`s followed by a `b`.
let pattern = Pattern::new("a+b").expect("regex is not invalid");

// Of course, the pattern matches an input where the entire sequence of
// characters matches the pattern:
assert!(pattern.display_matches(&"aaaaab"));

// And, since the pattern is unanchored, it will also match the
// sequence when it's followed by non-matching characters:
assert!(pattern.display_matches(&"hello world! aaaaab"));
```

```rust
fn new(pattern: &str) -> Result<Self, BuildError>
```



## matchers::Pattern::new_anchored

*Function*

Returns a new `Pattern` anchored at the beginning of the input stream,
or an error if the regex was invalid.

The returned `Pattern` will *only* match an occurence of the pattern in
an input sequence if the first character or byte in the input matches
the pattern. If this is not the desired behavior, use [`Pattern::new`]
instead.

For example:
```
use matchers::Pattern;

// This pattern matches any number of `a`s followed by a `b`.
let pattern = Pattern::new_anchored("a+b")
    .expect("regex is not invalid");

// The pattern matches an input where the entire sequence of
// characters matches the pattern:
assert!(pattern.display_matches(&"aaaaab"));

// Since the pattern is anchored, it will *not* match an input that
// begins with non-matching characters:
assert!(!pattern.display_matches(&"hello world! aaaaab"));

// ...however, if we create a pattern beginning with `.*?`, it will:
let pattern2 = Pattern::new_anchored(".*?a+b")
    .expect("regex is not invalid");
assert!(pattern2.display_matches(&"hello world! aaaaab"));
```

```rust
fn new_anchored(pattern: &str) -> Result<Self, BuildError>
```



