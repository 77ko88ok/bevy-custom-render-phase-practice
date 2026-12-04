**regex_syntax > ast**

# Module: ast

## Contents

**Modules**

- [`parse`](#parse) - This module provides a regular expression parser.
- [`print`](#print) - This module provides a regular expression printer for `Ast`.

**Structs**

- [`Alternation`](#alternation) - An alternation of regular expressions.
- [`Assertion`](#assertion) - A single zero-width assertion.
- [`CaptureName`](#capturename) - A capture name.
- [`ClassAscii`](#classascii) - An ASCII character class.
- [`ClassBracketed`](#classbracketed) - A bracketed character class, e.g., `[a-z0-9]`.
- [`ClassPerl`](#classperl) - A Perl character class.
- [`ClassSetBinaryOp`](#classsetbinaryop) - A Unicode character class set operation.
- [`ClassSetRange`](#classsetrange) - A single character class range in a set.
- [`ClassSetUnion`](#classsetunion) - A union of items inside a character class set.
- [`ClassUnicode`](#classunicode) - A Unicode character class.
- [`Comment`](#comment) - A comment from a regular expression with an associated span.
- [`Concat`](#concat) - A concatenation of regular expressions.
- [`Error`](#error) - An error that occurred while parsing a regular expression into an abstract
- [`Flags`](#flags) - A group of flags.
- [`FlagsItem`](#flagsitem) - A single item in a group of flags.
- [`Group`](#group) - A grouped regular expression.
- [`Literal`](#literal) - A single literal expression.
- [`Position`](#position) - A single position in a regular expression.
- [`Repetition`](#repetition) - A repetition operation applied to a regular expression.
- [`RepetitionOp`](#repetitionop) - The repetition operator itself.
- [`SetFlags`](#setflags) - A group of flags that is not applied to a particular regular expression.
- [`Span`](#span) - Span represents the position information of a single AST item.
- [`WithComments`](#withcomments) - An abstract syntax tree for a singular expression along with comments

**Enums**

- [`AssertionKind`](#assertionkind) - An assertion kind.
- [`Ast`](#ast) - An abstract syntax tree for a single regular expression.
- [`ClassAsciiKind`](#classasciikind) - The available ASCII character classes.
- [`ClassPerlKind`](#classperlkind) - The available Perl character classes.
- [`ClassSet`](#classset) - A character class set.
- [`ClassSetBinaryOpKind`](#classsetbinaryopkind) - The type of a Unicode character class set operation.
- [`ClassSetItem`](#classsetitem) - A single component of a character class set.
- [`ClassUnicodeKind`](#classunicodekind) - The available forms of Unicode character classes.
- [`ClassUnicodeOpKind`](#classunicodeopkind) - The type of op used in a Unicode character class.
- [`ErrorKind`](#errorkind) - The type of an error that occurred while building an AST.
- [`Flag`](#flag) - A single flag.
- [`FlagsItemKind`](#flagsitemkind) - The kind of an item in a group of flags.
- [`GroupKind`](#groupkind) - The kind of a group.
- [`HexLiteralKind`](#hexliteralkind) - The type of a Unicode hex literal.
- [`LiteralKind`](#literalkind) - The kind of a single literal expression.
- [`RepetitionKind`](#repetitionkind) - The kind of a repetition operator.
- [`RepetitionRange`](#repetitionrange) - A range repetition operator.
- [`SpecialLiteralKind`](#specialliteralkind) - The type of a special literal.

---

## regex_syntax::ast::Alternation

*Struct*

An alternation of regular expressions.

**Fields:**
- `span: Span` - The span of this alternation.
- `asts: alloc::vec::Vec<Ast>` - The alternate regular expressions.

**Methods:**

- `fn into_ast(self: Self) -> Ast` - Return this alternation as an AST.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::Assertion

*Struct*

A single zero-width assertion.

**Fields:**
- `span: Span` - The span of this assertion.
- `kind: AssertionKind` - The assertion kind, e.g., `\b` or `^`.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::AssertionKind

*Enum*

An assertion kind.

**Variants:**
- `StartLine` - `^`
- `EndLine` - `$`
- `StartText` - `\A`
- `EndText` - `\z`
- `WordBoundary` - `\b`
- `NotWordBoundary` - `\B`
- `WordBoundaryStart` - `\b{start}`
- `WordBoundaryEnd` - `\b{end}`
- `WordBoundaryStartAngle` - `\<` (alias for `\b{start}`)
- `WordBoundaryEndAngle` - `\>` (alias for `\b{end}`)
- `WordBoundaryStartHalf` - `\b{start-half}`
- `WordBoundaryEndHalf` - `\b{end-half}`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::Ast

*Enum*

An abstract syntax tree for a single regular expression.

An `Ast`'s `fmt::Display` implementation uses constant stack space and heap
space proportional to the size of the `Ast`.

This type defines its own destructor that uses constant stack space and
heap space proportional to the size of the `Ast`.

**Variants:**
- `Empty(alloc::boxed::Box<Span>)` - An empty regex that matches everything.
- `Flags(alloc::boxed::Box<SetFlags>)` - A set of flags, e.g., `(?is)`.
- `Literal(alloc::boxed::Box<Literal>)` - A single character literal, which includes escape sequences.
- `Dot(alloc::boxed::Box<Span>)` - The "any character" class.
- `Assertion(alloc::boxed::Box<Assertion>)` - A single zero-width assertion.
- `ClassUnicode(alloc::boxed::Box<ClassUnicode>)` - A single Unicode character class, e.g., `\pL` or `\p{Greek}`.
- `ClassPerl(alloc::boxed::Box<ClassPerl>)` - A single perl character class, e.g., `\d` or `\W`.
- `ClassBracketed(alloc::boxed::Box<ClassBracketed>)` - A single bracketed character class set, which may contain zero or more
- `Repetition(alloc::boxed::Box<Repetition>)` - A repetition operator applied to an arbitrary regular expression.
- `Group(alloc::boxed::Box<Group>)` - A grouped regular expression.
- `Alternation(alloc::boxed::Box<Alternation>)` - An alternation of regular expressions.
- `Concat(alloc::boxed::Box<Concat>)` - A concatenation of regular expressions.

**Methods:**

- `fn empty(span: Span) -> Ast` - Create an "empty" AST item.
- `fn flags(e: SetFlags) -> Ast` - Create a "flags" AST item.
- `fn literal(e: Literal) -> Ast` - Create a "literal" AST item.
- `fn dot(span: Span) -> Ast` - Create a "dot" AST item.
- `fn assertion(e: Assertion) -> Ast` - Create a "assertion" AST item.
- `fn class_unicode(e: ClassUnicode) -> Ast` - Create a "Unicode class" AST item.
- `fn class_perl(e: ClassPerl) -> Ast` - Create a "Perl class" AST item.
- `fn class_bracketed(e: ClassBracketed) -> Ast` - Create a "bracketed class" AST item.
- `fn repetition(e: Repetition) -> Ast` - Create a "repetition" AST item.
- `fn group(e: Group) -> Ast` - Create a "group" AST item.
- `fn alternation(e: Alternation) -> Ast` - Create a "alternation" AST item.
- `fn concat(e: Concat) -> Ast` - Create a "concat" AST item.
- `fn span(self: &Self) -> &Span` - Return the span of this abstract syntax tree.
- `fn is_empty(self: &Self) -> bool` - Return true if and only if this Ast is empty.

**Traits:** Eq

**Trait Implementations:**

- **Drop**
  - `fn drop(self: & mut Self)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::CaptureName

*Struct*

A capture name.

This corresponds to the name itself between the angle brackets in, e.g.,
`(?P<foo>expr)`.

**Fields:**
- `span: Span` - The span of this capture name.
- `name: alloc::string::String` - The capture name.
- `index: u32` - The capture index.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::ast::ClassAscii

*Struct*

An ASCII character class.

**Fields:**
- `span: Span` - The span of this class.
- `kind: ClassAsciiKind` - The kind of ASCII class.
- `negated: bool` - Whether the class is negated or not. e.g., `[[:alpha:]]` is not negated

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassAsciiKind

*Enum*

The available ASCII character classes.

**Variants:**
- `Alnum` - `[0-9A-Za-z]`
- `Alpha` - `[A-Za-z]`
- `Ascii` - `[\x00-\x7F]`
- `Blank` - `[ \t]`
- `Cntrl` - `[\x00-\x1F\x7F]`
- `Digit` - `[0-9]`
- `Graph` - `[!-~]`
- `Lower` - `[a-z]`
- `Print` - `[ -~]`
- `Punct` - ``[!-/:-@\[-`{-~]``
- `Space` - `[\t\n\v\f\r ]`
- `Upper` - `[A-Z]`
- `Word` - `[0-9A-Za-z_]`
- `Xdigit` - `[0-9A-Fa-f]`

**Methods:**

- `fn from_name(name: &str) -> Option<ClassAsciiKind>` - Return the corresponding ClassAsciiKind variant for the given name.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::ast::ClassBracketed

*Struct*

A bracketed character class, e.g., `[a-z0-9]`.

**Fields:**
- `span: Span` - The span of this class.
- `negated: bool` - Whether this class is negated or not. e.g., `[a]` is not negated but
- `kind: ClassSet` - The type of this set. A set is either a normal union of things, e.g.,

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassPerl

*Struct*

A Perl character class.

**Fields:**
- `span: Span` - The span of this class.
- `kind: ClassPerlKind` - The kind of Perl class.
- `negated: bool` - Whether the class is negated or not. e.g., `\d` is not negated but

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::ClassPerlKind

*Enum*

The available Perl character classes.

**Variants:**
- `Digit` - Decimal numbers.
- `Space` - Whitespace.
- `Word` - Word characters.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::ast::ClassSet

*Enum*

A character class set.

This type corresponds to the internal structure of a bracketed character
class. That is, every bracketed character is one of two types: a union of
items (literals, ranges, other bracketed classes) or a tree of binary set
operations.

**Variants:**
- `Item(ClassSetItem)` - An item, which can be a single literal, range, nested character class
- `BinaryOp(ClassSetBinaryOp)` - A single binary operation (i.e., &&, -- or ~~).

**Methods:**

- `fn union(ast: ClassSetUnion) -> ClassSet` - Build a set from a union.
- `fn span(self: &Self) -> &Span` - Return the span of this character class set.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Drop**
  - `fn drop(self: & mut Self)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::ast::ClassSetBinaryOp

*Struct*

A Unicode character class set operation.

**Fields:**
- `span: Span` - The span of this operation. e.g., the `a-z--[h-p]` in `[a-z--h-p]`.
- `kind: ClassSetBinaryOpKind` - The type of this set operation.
- `lhs: alloc::boxed::Box<ClassSet>` - The left hand side of the operation.
- `rhs: alloc::boxed::Box<ClassSet>` - The right hand side of the operation.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassSetBinaryOpKind

*Enum*

The type of a Unicode character class set operation.

Note that this doesn't explicitly represent union since there is no
explicit union operator. Concatenation inside a character class corresponds
to the union operation.

**Variants:**
- `Intersection` - The intersection of two sets, e.g., `\pN&&[a-z]`.
- `Difference` - The difference of two sets, e.g., `\pN--[0-9]`.
- `SymmetricDifference` - The symmetric difference of two sets. The symmetric difference is the

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassSetItem

*Enum*

A single component of a character class set.

**Variants:**
- `Empty(Span)` - An empty item.
- `Literal(Literal)` - A single literal.
- `Range(ClassSetRange)` - A range between two literals.
- `Ascii(ClassAscii)` - An ASCII character class, e.g., `[:alnum:]` or `[:punct:]`.
- `Unicode(ClassUnicode)` - A Unicode character class, e.g., `\pL` or `\p{Greek}`.
- `Perl(ClassPerl)` - A perl character class, e.g., `\d` or `\W`.
- `Bracketed(alloc::boxed::Box<ClassBracketed>)` - A bracketed character class set, which may contain zero or more
- `Union(ClassSetUnion)` - A union of items.

**Methods:**

- `fn span(self: &Self) -> &Span` - Return the span of this character class set item.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::ClassSetRange

*Struct*

A single character class range in a set.

**Fields:**
- `span: Span` - The span of this range.
- `start: Literal` - The start of this range.
- `end: Literal` - The end of this range.

**Methods:**

- `fn is_valid(self: &Self) -> bool` - Returns true if and only if this character class range is valid.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassSetUnion

*Struct*

A union of items inside a character class set.

**Fields:**
- `span: Span` - The span of the items in this operation. e.g., the `a-z0-9` in
- `items: alloc::vec::Vec<ClassSetItem>` - The sequence of items that make up this union.

**Methods:**

- `fn push(self: & mut Self, item: ClassSetItem)` - Push a new item in this union.
- `fn into_item(self: Self) -> ClassSetItem` - Return this union as a character class set item.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::ClassUnicode

*Struct*

A Unicode character class.

**Fields:**
- `span: Span` - The span of this class.
- `negated: bool` - Whether this class is negated or not.
- `kind: ClassUnicodeKind` - The kind of Unicode class.

**Methods:**

- `fn is_negated(self: &Self) -> bool` - Returns true if this class has been negated.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassUnicodeKind

*Enum*

The available forms of Unicode character classes.

**Variants:**
- `OneLetter(char)` - A one letter abbreviated class, e.g., `\pN`.
- `Named(alloc::string::String)` - A binary property, general category or script. The string may be
- `NamedValue{ op: ClassUnicodeOpKind, name: alloc::string::String, value: alloc::string::String }` - A property name and an associated value.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::ClassUnicodeOpKind

*Enum*

The type of op used in a Unicode character class.

**Variants:**
- `Equal` - A property set to a specific value, e.g., `\p{scx=Katakana}`.
- `Colon` - A property set to a specific value using a colon, e.g.,
- `NotEqual` - A property that isn't a particular value, e.g., `\p{scx!=Katakana}`.

**Methods:**

- `fn is_equal(self: &Self) -> bool` - Whether the op is an equality op or not.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::Comment

*Struct*

A comment from a regular expression with an associated span.

A regular expression can only contain comments when the `x` flag is
enabled.

**Fields:**
- `span: Span` - The span of this comment, including the beginning `#` and ending `\n`.
- `comment: alloc::string::String` - The comment text, starting with the first character following the `#`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::Concat

*Struct*

A concatenation of regular expressions.

**Fields:**
- `span: Span` - The span of this concatenation.
- `asts: alloc::vec::Vec<Ast>` - The concatenation regular expressions.

**Methods:**

- `fn into_ast(self: Self) -> Ast` - Return this concatenation as an AST.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::Error

*Struct*

An error that occurred while parsing a regular expression into an abstract
syntax tree.

Note that not all ASTs represents a valid regular expression. For example,
an AST is constructed without error for `\p{Quux}`, but `Quux` is not a
valid Unicode property name. That particular error is reported when
translating an AST to the high-level intermediate representation (`HIR`).

**Methods:**

- `fn kind(self: &Self) -> &ErrorKind` - Return the type of this error.
- `fn pattern(self: &Self) -> &str` - The original pattern string in which this error occurred.
- `fn span(self: &Self) -> &Span` - Return the span at which this error occurred.
- `fn auxiliary_span(self: &Self) -> Option<&Span>` - Return an auxiliary span. This span exists only for some errors that

**Traits:** Error, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::ast::ErrorKind

*Enum*

The type of an error that occurred while building an AST.

This error type is marked as `non_exhaustive`. This means that adding a
new variant is not considered a breaking change.

**Variants:**
- `CaptureLimitExceeded` - The capturing group limit was exceeded.
- `ClassEscapeInvalid` - An invalid escape sequence was found in a character class set.
- `ClassRangeInvalid` - An invalid character class range was found. An invalid range is any
- `ClassRangeLiteral` - An invalid range boundary was found in a character class. Range
- `ClassUnclosed` - An opening `[` was found with no corresponding closing `]`.
- `DecimalEmpty` - Note that this error variant is no longer used. Namely, a decimal
- `DecimalInvalid` - An invalid decimal number was given where one was expected.
- `EscapeHexEmpty` - A bracketed hex literal was empty.
- `EscapeHexInvalid` - A bracketed hex literal did not correspond to a Unicode scalar value.
- `EscapeHexInvalidDigit` - An invalid hexadecimal digit was found.
- `EscapeUnexpectedEof` - EOF was found before an escape sequence was completed.
- `EscapeUnrecognized` - An unrecognized escape sequence.
- `FlagDanglingNegation` - A dangling negation was used when setting flags, e.g., `i-`.
- `FlagDuplicate{ original: Span }` - A flag was used twice, e.g., `i-i`.
- `FlagRepeatedNegation{ original: Span }` - The negation operator was used twice, e.g., `-i-s`.
- `FlagUnexpectedEof` - Expected a flag but got EOF, e.g., `(?`.
- `FlagUnrecognized` - Unrecognized flag, e.g., `a`.
- `GroupNameDuplicate{ original: Span }` - A duplicate capture name was found.
- `GroupNameEmpty` - A capture group name is empty, e.g., `(?P<>abc)`.
- `GroupNameInvalid` - An invalid character was seen for a capture group name. This includes
- `GroupNameUnexpectedEof` - A closing `>` could not be found for a capture group name.
- `GroupUnclosed` - An unclosed group, e.g., `(ab`.
- `GroupUnopened` - An unopened group, e.g., `ab)`.
- `NestLimitExceeded(u32)` - The nest limit was exceeded. The limit stored here is the limit
- `RepetitionCountInvalid` - The range provided in a counted repetition operator is invalid. The
- `RepetitionCountDecimalEmpty` - An opening `{` was not followed by a valid decimal value.
- `RepetitionCountUnclosed` - An opening `{` was found with no corresponding closing `}`.
- `RepetitionMissing` - A repetition operator was applied to a missing sub-expression. This
- `SpecialWordBoundaryUnclosed` - The special word boundary syntax, `\b{something}`, was used, but
- `SpecialWordBoundaryUnrecognized` - The special word boundary syntax, `\b{something}`, was used, but
- `SpecialWordOrRepetitionUnexpectedEof` - The syntax `\b{` was observed, but afterwards the end of the pattern
- `UnicodeClassInvalid` - The Unicode class is not valid. This typically occurs when a `\p` is
- `UnsupportedBackreference` - When octal support is disabled, this error is produced when an octal
- `UnsupportedLookAround` - When syntax similar to PCRE's look-around is used, this error is

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::Flag

*Enum*

A single flag.

**Variants:**
- `CaseInsensitive` - `i`
- `MultiLine` - `m`
- `DotMatchesNewLine` - `s`
- `SwapGreed` - `U`
- `Unicode` - `u`
- `CRLF` - `R`
- `IgnoreWhitespace` - `x`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::Flags

*Struct*

A group of flags.

This corresponds only to the sequence of flags themselves, e.g., `is-u`.

**Fields:**
- `span: Span` - The span of this group of flags.
- `items: alloc::vec::Vec<FlagsItem>` - A sequence of flag items. Each item is either a flag or a negation

**Methods:**

- `fn add_item(self: & mut Self, item: FlagsItem) -> Option<usize>` - Add the given item to this sequence of flags.
- `fn flag_state(self: &Self, flag: Flag) -> Option<bool>` - Returns the state of the given flag in this set.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::FlagsItem

*Struct*

A single item in a group of flags.

**Fields:**
- `span: Span` - The span of this item.
- `kind: FlagsItemKind` - The kind of this item.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::FlagsItemKind

*Enum*

The kind of an item in a group of flags.

**Variants:**
- `Negation` - A negation operator applied to all subsequent flags in the enclosing
- `Flag(Flag)` - A single flag in a group.

**Methods:**

- `fn is_negation(self: &Self) -> bool` - Returns true if and only if this item is a negation operator.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::Group

*Struct*

A grouped regular expression.

This includes both capturing and non-capturing groups. This does **not**
include flag-only groups like `(?is)`, but does contain any group that
contains a sub-expression, e.g., `(a)`, `(?P<name>a)`, `(?:a)` and
`(?is:a)`.

**Fields:**
- `span: Span` - The span of this group.
- `kind: GroupKind` - The kind of this group.
- `ast: alloc::boxed::Box<Ast>` - The regular expression in this group.

**Methods:**

- `fn flags(self: &Self) -> Option<&Flags>` - If this group is non-capturing, then this returns the (possibly empty)
- `fn is_capturing(self: &Self) -> bool` - Returns true if and only if this group is capturing.
- `fn capture_index(self: &Self) -> Option<u32>` - Returns the capture index of this group, if this is a capturing group.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::GroupKind

*Enum*

The kind of a group.

**Variants:**
- `CaptureIndex(u32)` - `(a)`
- `CaptureName{ starts_with_p: bool, name: CaptureName }` - `(?<name>a)` or `(?P<name>a)`
- `NonCapturing(Flags)` - `(?:a)` and `(?i:a)`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::HexLiteralKind

*Enum*

The type of a Unicode hex literal.

Note that all variants behave the same when used with brackets. They only
differ when used without brackets in the number of hex digits that must
follow.

**Variants:**
- `X` - A `\x` prefix. When used without brackets, this form is limited to
- `UnicodeShort` - A `\u` prefix. When used without brackets, this form is limited to
- `UnicodeLong` - A `\U` prefix. When used without brackets, this form is limited to

**Methods:**

- `fn digits(self: &Self) -> u32` - The number of digits that must be used with this literal form when

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::Literal

*Struct*

A single literal expression.

A literal corresponds to a single Unicode scalar value. Literals may be
represented in their literal form, e.g., `a` or in their escaped form,
e.g., `\x61`.

**Fields:**
- `span: Span` - The span of this literal.
- `kind: LiteralKind` - The kind of this literal.
- `c: char` - The Unicode scalar value corresponding to this literal.

**Methods:**

- `fn byte(self: &Self) -> Option<u8>` - If this literal was written as a `\x` hex escape, then this returns

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::LiteralKind

*Enum*

The kind of a single literal expression.

**Variants:**
- `Verbatim` - The literal is written verbatim, e.g., `a` or `☃`.
- `Meta` - The literal is written as an escape because it is otherwise a special
- `Superfluous` - The literal is written as an escape despite the fact that the escape is
- `Octal` - The literal is written as an octal escape, e.g., `\141`.
- `HexFixed(HexLiteralKind)` - The literal is written as a hex code with a fixed number of digits
- `HexBrace(HexLiteralKind)` - The literal is written as a hex code with a bracketed number of
- `Special(SpecialLiteralKind)` - The literal is written as a specially recognized escape, e.g., `\f`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::Position

*Struct*

A single position in a regular expression.

A position encodes one half of a span, and include the byte offset, line
number and column number.

**Fields:**
- `offset: usize` - The absolute offset of this position, starting at `0` from the
- `line: usize` - The line number, starting at `1`.
- `column: usize` - The approximate column number, starting at `1`.

**Methods:**

- `fn new(offset: usize, line: usize, column: usize) -> Position` - Create a new position with the given information.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## regex_syntax::ast::Repetition

*Struct*

A repetition operation applied to a regular expression.

**Fields:**
- `span: Span` - The span of this operation.
- `op: RepetitionOp` - The actual operation.
- `greedy: bool` - Whether this operation was applied greedily or not.
- `ast: alloc::boxed::Box<Ast>` - The regular expression under repetition.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::RepetitionKind

*Enum*

The kind of a repetition operator.

**Variants:**
- `ZeroOrOne` - `?`
- `ZeroOrMore` - `*`
- `OneOrMore` - `+`
- `Range(RepetitionRange)` - `{m,n}`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::RepetitionOp

*Struct*

The repetition operator itself.

**Fields:**
- `span: Span` - The span of this operator. This includes things like `+`, `*?` and
- `kind: RepetitionKind` - The type of operation.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::RepetitionRange

*Enum*

A range repetition operator.

**Variants:**
- `Exactly(u32)` - `{m}`
- `AtLeast(u32)` - `{m,}`
- `Bounded(u32, u32)` - `{m,n}`

**Methods:**

- `fn is_valid(self: &Self) -> bool` - Returns true if and only if this repetition range is valid.

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::SetFlags

*Struct*

A group of flags that is not applied to a particular regular expression.

**Fields:**
- `span: Span` - The span of these flags, including the grouping parentheses.
- `flags: Flags` - The actual sequence of flags.

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## regex_syntax::ast::Span

*Struct*

Span represents the position information of a single AST item.

All span positions are absolute byte offsets that can be used on the
original regular expression that was parsed.

**Fields:**
- `start: Position` - The start byte offset.
- `end: Position` - The end byte offset.

**Methods:**

- `fn new(start: Position, end: Position) -> Span` - Create a new span with the given positions.
- `fn splat(pos: Position) -> Span` - Create a new span using the given position as the start and end.
- `fn with_start(self: Self, pos: Position) -> Span` - Create a new span by replacing the starting the position with the one
- `fn with_end(self: Self, pos: Position) -> Span` - Create a new span by replacing the ending the position with the one
- `fn is_one_line(self: &Self) -> bool` - Returns true if and only if this span occurs on a single line.
- `fn is_empty(self: &Self) -> bool` - Returns true if and only if this span is empty. That is, it points to

**Traits:** Eq, Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Span) -> Ordering`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Span) -> Option<Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::SpecialLiteralKind

*Enum*

The type of a special literal.

A special literal is a special escape sequence recognized by the regex
parser, e.g., `\f` or `\n`.

**Variants:**
- `Bell` - Bell, spelled `\a` (`\x07`).
- `FormFeed` - Form feed, spelled `\f` (`\x0C`).
- `Tab` - Tab, spelled `\t` (`\x09`).
- `LineFeed` - Line feed, spelled `\n` (`\x0A`).
- `CarriageReturn` - Carriage return, spelled `\r` (`\x0D`).
- `VerticalTab` - Vertical tab, spelled `\v` (`\x0B`).
- `Space` - Space, spelled `\ ` (`\x20`). Note that this can only appear when

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## regex_syntax::ast::WithComments

*Struct*

An abstract syntax tree for a singular expression along with comments
found.

Comments are not stored in the tree itself to avoid complexity. Each
comment contains a span of precisely where it occurred in the original
regular expression.

**Fields:**
- `ast: Ast` - The actual ast.
- `comments: alloc::vec::Vec<Comment>` - All comments found in the original regular expression.

**Traits:** Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## Module: parse

This module provides a regular expression parser.



## Module: print

This module provides a regular expression printer for `Ast`.



