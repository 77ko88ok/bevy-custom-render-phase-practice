**regex_automata > util > captures > GroupInfo**

# Module: util::captures::GroupInfo

## Contents

**Functions**

- [`all_names`](#all_names) - Return an iterator of all capture groups for all patterns supported by
- [`group_len`](#group_len) - Return the number of capture groups in a pattern.
- [`pattern_names`](#pattern_names) - Return an iterator of all capture groups and their names (if present)
- [`slot`](#slot) - Returns the starting slot corresponding to the given capturing group
- [`slot_len`](#slot_len) - Returns the total number of slots in this `GroupInfo` across all
- [`slots`](#slots) - Returns the starting and ending slot corresponding to the given

---

## regex_automata::util::captures::GroupInfo::all_names

*Function*

Return an iterator of all capture groups for all patterns supported by
this `GroupInfo`. Each item yielded is a triple of the group's pattern
ID, index in the pattern and the group's name, if present.

# Example

This example shows how to get a list of all capture groups found in
one NFA, potentially spanning multiple patterns.

```
use regex_automata::{nfa::thompson::NFA, PatternID};

let nfa = NFA::new_many(&[
    r"(?P<foo>a)",
    r"a",
    r"(a)",
])?;
let expected = vec![
    (PatternID::must(0), 0, None),
    (PatternID::must(0), 1, Some("foo")),
    (PatternID::must(1), 0, None),
    (PatternID::must(2), 0, None),
    (PatternID::must(2), 1, None),
];
let got: Vec<(PatternID, usize, Option<&str>)> =
    nfa.group_info().all_names().collect();
assert_eq!(expected, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

Unlike other capturing group related routines, this routine doesn't
panic even if captures aren't enabled on this NFA:

```
use regex_automata::nfa::thompson::{NFA, WhichCaptures};

let nfa = NFA::compiler()
    .configure(NFA::config().which_captures(WhichCaptures::None))
    .build_many(&[
        r"(?P<foo>a)",
        r"a",
        r"(a)",
    ])?;
// When captures aren't enabled, there's nothing to return.
assert_eq!(0, nfa.group_info().all_names().count());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn all_names(self: &Self) -> GroupInfoAllNames
```



## regex_automata::util::captures::GroupInfo::group_len

*Function*

Return the number of capture groups in a pattern.

If the pattern ID is invalid, then this returns `0`.

# Example

This example shows how the values returned by this routine may vary
for different patterns and NFA configurations.

```
use regex_automata::{nfa::thompson::{NFA, WhichCaptures}, PatternID};

let nfa = NFA::new(r"(a)(b)(c)")?;
// There are 3 explicit groups in the pattern's concrete syntax and
// 1 unnamed and implicit group spanning the entire pattern.
assert_eq!(4, nfa.group_info().group_len(PatternID::ZERO));

let nfa = NFA::new(r"abc")?;
// There is just the unnamed implicit group.
assert_eq!(1, nfa.group_info().group_len(PatternID::ZERO));

let nfa = NFA::compiler()
    .configure(NFA::config().which_captures(WhichCaptures::None))
    .build(r"abc")?;
// We disabled capturing groups, so there are none.
assert_eq!(0, nfa.group_info().group_len(PatternID::ZERO));

let nfa = NFA::compiler()
    .configure(NFA::config().which_captures(WhichCaptures::None))
    .build(r"(a)(b)(c)")?;
// We disabled capturing groups, so there are none, even if there are
// explicit groups in the concrete syntax.
assert_eq!(0, nfa.group_info().group_len(PatternID::ZERO));

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn group_len(self: &Self, pid: PatternID) -> usize
```



## regex_automata::util::captures::GroupInfo::pattern_names

*Function*

Return an iterator of all capture groups and their names (if present)
for a particular pattern.

If the given pattern ID is invalid or if this `GroupInfo` is empty,
then the iterator yields no elements.

The number of elements yielded by this iterator is always equal to
the result of calling [`GroupInfo::group_len`] with the same
`PatternID`.

# Example

This example shows how to get a list of all capture group names for
a particular pattern.

```
use regex_automata::{nfa::thompson::NFA, PatternID};

let nfa = NFA::new(r"(a)(?P<foo>b)(c)(d)(?P<bar>e)")?;
// The first is the implicit group that is always unnamed. The next
// 5 groups are the explicit groups found in the concrete syntax above.
let expected = vec![None, None, Some("foo"), None, None, Some("bar")];
let got: Vec<Option<&str>> =
    nfa.group_info().pattern_names(PatternID::ZERO).collect();
assert_eq!(expected, got);

// Using an invalid pattern ID will result in nothing yielded.
let got = nfa.group_info().pattern_names(PatternID::must(999)).count();
assert_eq!(0, got);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn pattern_names(self: &Self, pid: PatternID) -> GroupInfoPatternNames
```



## regex_automata::util::captures::GroupInfo::slot

*Function*

Returns the starting slot corresponding to the given capturing group
for the given pattern. The ending slot is always one more than the
value returned.

If either the pattern ID or the capture index is invalid, then this
returns None.

# Example

This example shows that the starting slots for the first capturing
group of each pattern are distinct.

```
use regex_automata::{nfa::thompson::NFA, PatternID};

let nfa = NFA::new_many(&["a", "b"])?;
assert_ne!(
    nfa.group_info().slot(PatternID::must(0), 0),
    nfa.group_info().slot(PatternID::must(1), 0),
);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn slot(self: &Self, pid: PatternID, group_index: usize) -> Option<usize>
```



## regex_automata::util::captures::GroupInfo::slot_len

*Function*

Returns the total number of slots in this `GroupInfo` across all
patterns.

The total number of slots is always twice the total number of capturing
groups, including both implicit and explicit groups.

# Example

This example shows the relationship between the number of capturing
groups and slots.

```
use regex_automata::util::captures::GroupInfo;

// There are 11 total groups here.
let info = GroupInfo::new(vec![
    vec![None, Some("foo")],
    vec![None],
    vec![None, None, None, Some("bar"), None],
    vec![None, None, Some("foo")],
])?;
// 2 slots per group gives us 11*2=22 slots.
assert_eq!(22, info.slot_len());

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn slot_len(self: &Self) -> usize
```



## regex_automata::util::captures::GroupInfo::slots

*Function*

Returns the starting and ending slot corresponding to the given
capturing group for the given pattern. The ending slot is always one
more than the starting slot returned.

Note that this is like [`GroupInfo::slot`], except that it also returns
the ending slot value for convenience.

If either the pattern ID or the capture index is invalid, then this
returns None.

# Example

This example shows that the starting slots for the first capturing
group of each pattern are distinct.

```
use regex_automata::{nfa::thompson::NFA, PatternID};

let nfa = NFA::new_many(&["a", "b"])?;
assert_ne!(
    nfa.group_info().slots(PatternID::must(0), 0),
    nfa.group_info().slots(PatternID::must(1), 0),
);

// Also, the start and end slot values are never equivalent.
let (start, end) = nfa.group_info().slots(PatternID::ZERO, 0).unwrap();
assert_ne!(start, end);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn slots(self: &Self, pid: PatternID, group_index: usize) -> Option<(usize, usize)>
```



