**aho_corasick > nfa**

# Module: nfa

## Contents

**Modules**

- [`contiguous`](#contiguous) - Provides a contiguous NFA implementation of Aho-Corasick.
- [`noncontiguous`](#noncontiguous) - Provides a noncontiguous NFA implementation of Aho-Corasick.

---

## Module: contiguous

Provides a contiguous NFA implementation of Aho-Corasick.

This is a low-level API that generally only needs to be used in niche
circumstances. When possible, prefer using [`AhoCorasick`](crate::AhoCorasick)
instead of a contiguous NFA directly. Using an `NFA` directly is typically only
necessary when one needs access to the [`Automaton`] trait implementation.



## Module: noncontiguous

Provides a noncontiguous NFA implementation of Aho-Corasick.

This is a low-level API that generally only needs to be used in niche
circumstances. When possible, prefer using [`AhoCorasick`](crate::AhoCorasick)
instead of a noncontiguous NFA directly. Using an `NFA` directly is typically
only necessary when one needs access to the [`Automaton`] trait implementation.



