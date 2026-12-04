**regex_automata > util > alphabet > ByteClasses**

# Module: util::alphabet::ByteClasses

## Contents

**Functions**

- [`elements`](#elements) - Returns an iterator of the bytes in the given equivalence class.
- [`iter`](#iter) - Returns an iterator over all equivalence classes in this set.
- [`representatives`](#representatives) - Returns an iterator over a sequence of representative bytes from each

---

## regex_automata::util::alphabet::ByteClasses::elements

*Function*

Returns an iterator of the bytes in the given equivalence class.

This is useful when one needs to know the actual bytes that belong to
an equivalence class. For example, conceptually speaking, accelerating
a DFA state occurs when a state only has a few outgoing transitions.
But in reality, what is required is that there are only a small
number of distinct bytes that can lead to an outgoing transition. The
difference is that any one transition can correspond to an equivalence
class which may contains many bytes. Therefore, DFA state acceleration
considers the actual elements in each equivalence class of each
outgoing transition.

# Example

This shows an example of how to get all of the elements in an
equivalence class.

```
use regex_automata::{nfa::thompson::NFA, util::alphabet::Unit};

let nfa = NFA::new("[a-z]+")?;
let classes = nfa.byte_classes();
let elements: Vec<Unit> = classes.elements(Unit::u8(1)).collect();
let expected: Vec<Unit> = (b'a'..=b'z').map(Unit::u8).collect();
assert_eq!(expected, elements);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn elements(self: &Self, class: Unit) -> ByteClassElements
```



## regex_automata::util::alphabet::ByteClasses::iter

*Function*

Returns an iterator over all equivalence classes in this set.

```rust
fn iter(self: &Self) -> ByteClassIter
```



## regex_automata::util::alphabet::ByteClasses::representatives

*Function*

Returns an iterator over a sequence of representative bytes from each
equivalence class within the range of bytes given.

When the given range is unbounded on both sides, the iterator yields
exactly N items, where N is equivalent to the number of equivalence
classes. Each item is an arbitrary byte drawn from each equivalence
class.

This is useful when one is determinizing an NFA and the NFA's alphabet
hasn't been converted to equivalence classes. Picking an arbitrary byte
from each equivalence class then permits a full exploration of the NFA
instead of using every possible byte value and thus potentially saves
quite a lot of redundant work.

# Example

This shows an example of what a complete sequence of representatives
might look like from a real example.

```
use regex_automata::{nfa::thompson::NFA, util::alphabet::Unit};

let nfa = NFA::new("[a-z]+")?;
let classes = nfa.byte_classes();
let reps: Vec<Unit> = classes.representatives(..).collect();
// Note that the specific byte values yielded are not guaranteed!
let expected = vec![
    Unit::u8(b'\x00'),
    Unit::u8(b'a'),
    Unit::u8(b'{'),
    Unit::eoi(3),
];
assert_eq!(expected, reps);

# Ok::<(), Box<dyn std::error::Error>>(())
```

Note though, that you can ask for an arbitrary range of bytes, and only
representatives for that range will be returned:

```
use regex_automata::{nfa::thompson::NFA, util::alphabet::Unit};

let nfa = NFA::new("[a-z]+")?;
let classes = nfa.byte_classes();
let reps: Vec<Unit> = classes.representatives(b'A'..=b'z').collect();
// Note that the specific byte values yielded are not guaranteed!
let expected = vec![
    Unit::u8(b'A'),
    Unit::u8(b'a'),
];
assert_eq!(expected, reps);

# Ok::<(), Box<dyn std::error::Error>>(())
```

```rust
fn representatives<R>(self: &Self, range: R) -> ByteClassRepresentatives
```



