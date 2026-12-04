**regex_automata > nfa > thompson > compiler**

# Module: nfa::thompson::compiler

## Contents

**Structs**

- [`Compiler`](#compiler) - A builder for compiling an NFA from a regex's high-level intermediate
- [`Config`](#config) - The configuration used for a Thompson NFA compiler.

**Enums**

- [`WhichCaptures`](#whichcaptures) - A configuration indicating which kinds of

---

## regex_automata::nfa::thompson::compiler::Compiler

*Struct*

A builder for compiling an NFA from a regex's high-level intermediate
representation (HIR).

This compiler provides a way to translate a parsed regex pattern into an
NFA state graph. The NFA state graph can either be used directly to execute
a search (e.g., with a Pike VM), or it can be further used to build a DFA.

This compiler provides APIs both for compiling regex patterns directly from
their concrete syntax, or via a [`regex_syntax::hir::Hir`].

This compiler has various options that may be configured via
[`thompson::Config`](Config).

Note that a compiler is not the same as a [`thompson::Builder`](Builder).
A `Builder` provides a lower level API that is uncoupled from a regex
pattern's concrete syntax or even its HIR. Instead, it permits stitching
together an NFA by hand. See its docs for examples.

# Example: compilation from concrete syntax

This shows how to compile an NFA from a pattern string while setting a size
limit on how big the NFA is allowed to be (in terms of bytes of heap used).

```
use regex_automata::{
    nfa::thompson::{NFA, pikevm::PikeVM},
    Match,
};

let config = NFA::config().nfa_size_limit(Some(1_000));
let nfa = NFA::compiler().configure(config).build(r"(?-u)\w")?;

let re = PikeVM::new_from_nfa(nfa)?;
let mut cache = re.create_cache();
let mut caps = re.create_captures();
let expected = Some(Match::must(0, 3..4));
re.captures(&mut cache, "!@#A#@!", &mut caps);
assert_eq!(expected, caps.get_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

# Example: compilation from HIR

This shows how to hand assemble a regular expression via its HIR, and then
compile an NFA directly from it.

```
use regex_automata::{nfa::thompson::{NFA, pikevm::PikeVM}, Match};
use regex_syntax::hir::{Hir, Class, ClassBytes, ClassBytesRange};

let hir = Hir::class(Class::Bytes(ClassBytes::new(vec![
    ClassBytesRange::new(b'0', b'9'),
    ClassBytesRange::new(b'A', b'Z'),
    ClassBytesRange::new(b'_', b'_'),
    ClassBytesRange::new(b'a', b'z'),
])));

let config = NFA::config().nfa_size_limit(Some(1_000));
let nfa = NFA::compiler().configure(config).build_from_hir(&hir)?;

let re = PikeVM::new_from_nfa(nfa)?;
let mut cache = re.create_cache();
let mut caps = re.create_captures();
let expected = Some(Match::must(0, 3..4));
re.captures(&mut cache, "!@#A#@!", &mut caps);
assert_eq!(expected, caps.get_match());

# Ok::<(), Box<dyn std::error::Error>>(())
```

**Methods:**

- `fn new() -> Compiler` - Create a new NFA builder with its default configuration.
- `fn build(self: &Self, pattern: &str) -> Result<NFA, BuildError>` - Compile the given regular expression pattern into an NFA.
- `fn build_many<P>(self: &Self, patterns: &[P]) -> Result<NFA, BuildError>` - Compile the given regular expression patterns into a single NFA.
- `fn build_from_hir(self: &Self, expr: &Hir) -> Result<NFA, BuildError>` - Compile the given high level intermediate representation of a regular
- `fn build_many_from_hir<H>(self: &Self, exprs: &[H]) -> Result<NFA, BuildError>` - Compile the given high level intermediate representations of regular
- `fn configure(self: & mut Self, config: Config) -> & mut Compiler` - Apply the given NFA configuration options to this builder.
- `fn syntax(self: & mut Self, config: crate::util::syntax::Config) -> & mut Compiler` - Set the syntax configuration for this builder using

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_automata::nfa::thompson::compiler::Config

*Struct*

The configuration used for a Thompson NFA compiler.

**Methods:**

- `fn new() -> Config` - Return a new default Thompson NFA compiler configuration.
- `fn utf8(self: Self, yes: bool) -> Config` - Whether to enable UTF-8 mode during search or not.
- `fn reverse(self: Self, yes: bool) -> Config` - Reverse the NFA.
- `fn nfa_size_limit(self: Self, bytes: Option<usize>) -> Config` - Sets an approximate size limit on the total heap used by the NFA being
- `fn shrink(self: Self, yes: bool) -> Config` - Apply best effort heuristics to shrink the NFA at the expense of more
- `fn captures(self: Self, yes: bool) -> Config` - Whether to include 'Capture' states in the NFA.
- `fn which_captures(self: Self, which_captures: WhichCaptures) -> Config` - Configures what kinds of capture groups are compiled into
- `fn look_matcher(self: Self, m: LookMatcher) -> Config` - Sets the look-around matcher that should be used with this NFA.
- `fn get_utf8(self: &Self) -> bool` - Returns whether this configuration has enabled UTF-8 mode.
- `fn get_reverse(self: &Self) -> bool` - Returns whether this configuration has enabled reverse NFA compilation.
- `fn get_nfa_size_limit(self: &Self) -> Option<usize>` - Return the configured NFA size limit, if it exists, in the number of
- `fn get_shrink(self: &Self) -> bool` - Return whether NFA shrinking is enabled.
- `fn get_captures(self: &Self) -> bool` - Return whether NFA compilation is configured to produce capture states.
- `fn get_which_captures(self: &Self) -> WhichCaptures` - Return what kinds of capture states will be compiled into an NFA.
- `fn get_look_matcher(self: &Self) -> LookMatcher` - Return the look-around matcher for this NFA.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_automata::nfa::thompson::compiler::WhichCaptures

*Enum*

A configuration indicating which kinds of
[`State::Capture`](crate::nfa::thompson::State::Capture) states to include.

This configuration can be used with [`Config::which_captures`] to control
which capture states are compiled into a Thompson NFA.

The default configuration is [`WhichCaptures::All`].

**Variants:**
- `All` - All capture states, including those corresponding to both implicit and
- `Implicit` - Only capture states corresponding to implicit capture groups are
- `None` - No capture states are compiled into the Thompson NFA.

**Methods:**

- `fn is_none(self: &Self) -> bool` - Returns true if this configuration indicates that no capture states
- `fn is_any(self: &Self) -> bool` - Returns true if this configuration indicates that some capture states

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Default**
  - `fn default() -> Self`



