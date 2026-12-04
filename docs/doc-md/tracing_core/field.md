**tracing_core > field**

# Module: field

## Contents

**Structs**

- [`DebugValue`](#debugvalue) - A `Value` which serializes as a string using `fmt::Debug`.
- [`DisplayValue`](#displayvalue) - A `Value` which serializes using `fmt::Display`.
- [`Empty`](#empty) - An empty field.
- [`Field`](#field) - An opaque key allowing _O_(1) access to a field in a `Span`'s key-value
- [`FieldSet`](#fieldset) - Describes the fields present on a span.
- [`Iter`](#iter) - An iterator over a set of fields.
- [`ValueSet`](#valueset) - A set of fields and values for a span.

**Functions**

- [`debug`](#debug) - Wraps a type implementing `fmt::Debug` as a `Value` that can be
- [`display`](#display) - Wraps a type implementing `fmt::Display` as a `Value` that can be

**Traits**

- [`Value`](#value) - A field value of an erased type.
- [`Visit`](#visit) - Visits typed values.

---

## tracing_core::field::DebugValue

*Struct*

A `Value` which serializes as a string using `fmt::Debug`.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Value**
  - `fn record(self: &Self, key: &Field, visitor: & mut dyn Visit)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::field::DisplayValue

*Struct*

A `Value` which serializes using `fmt::Display`.

Uses `record_debug` in the `Value` implementation to
avoid an unnecessary evaluation.

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Value**
  - `fn record(self: &Self, key: &Field, visitor: & mut dyn Visit)`



## tracing_core::field::Empty

*Struct*

An empty field.

This can be used to indicate that the value of a field is not currently
present but will be recorded later.

When a field's value is `Empty`. it will not be recorded.

**Unit Struct**

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Value**
  - `fn record(self: &Self, _: &Field, _: & mut dyn Visit)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## tracing_core::field::Field

*Struct*

An opaque key allowing _O_(1) access to a field in a `Span`'s key-value
data.

As keys are defined by the _metadata_ of a span, rather than by an
individual instance of a span, a key may be used to access the same field
across all instances of a given span with the same metadata. Thus, when a
subscriber observes a new span, it need only access a field by name _once_,
and use the key for that name for all other accesses.

**Methods:**

- `fn callsite(self: &Self) -> callsite::Identifier` - Returns an [`Identifier`] that uniquely identifies the [`Callsite`]
- `fn name(self: &Self) -> &'static str` - Returns a string representing the name of the field.
- `fn index(self: &Self) -> usize` - Returns the index of this field in its [`FieldSet`].

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsRef**
  - `fn as_ref(self: &Self) -> &str`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::field::FieldSet

*Struct*

Describes the fields present on a span.

## Equality

In well-behaved applications, two `FieldSet`s [initialized] with equal
[callsite identifiers] will have identical fields. Consequently, in release
builds, [`FieldSet::eq`] *only* checks that its arguments have equal
callsites. However, the equality of field names is checked in debug builds.

[initialized]: Self::new
[callsite identifiers]: callsite::Identifier

**Methods:**

- `fn new(names: &'static [&'static str], callsite: callsite::Identifier) -> Self` - Constructs a new `FieldSet` with the given array of field names and callsite.
- `fn field<Q>(self: &Self, name: &Q) -> Option<Field>` - Returns the [`Field`] named `name`, or `None` if no such field exists.
- `fn contains(self: &Self, field: &Field) -> bool` - Returns `true` if `self` contains the given `field`.
- `fn iter(self: &Self) -> Iter` - Returns an iterator over the `Field`s in this `FieldSet`.
- `fn len(self: &Self) -> usize` - Returns the number of fields in this `FieldSet`.
- `fn is_empty(self: &Self) -> bool` - Returns whether or not this `FieldSet` has fields.

**Traits:** Eq

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::field::Iter

*Struct*

An iterator over a set of fields.

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<Field>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## tracing_core::field::Value

*Trait*

A field value of an erased type.

Implementors of `Value` may call the appropriate typed recording methods on
the [visitor] passed to their `record` method in order to indicate how
their data should be recorded.

[visitor]: Visit

**Methods:**

- `record`: Visits this value with the given `Visitor`.



## tracing_core::field::ValueSet

*Struct*

A set of fields and values for a span.

**Generic Parameters:**
- 'a

**Methods:**

- `fn callsite(self: &Self) -> callsite::Identifier` - Returns an [`Identifier`] that uniquely identifies the [`Callsite`]
- `fn record(self: &Self, visitor: & mut dyn Visit)` - Visits all the fields in this `ValueSet` with the provided [visitor].
- `fn len(self: &Self) -> usize` - Returns the number of fields in this `ValueSet` that would be visited
- `fn is_empty(self: &Self) -> bool` - Returns true if this `ValueSet` contains _no_ values.

**Trait Implementations:**

- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::field::Visit

*Trait*

Visits typed values.

An instance of `Visit` ("a visitor") represents the logic necessary to
record field values of various types. When an implementor of [`Value`] is
[recorded], it calls the appropriate method on the provided visitor to
indicate the type that value should be recorded as.

When a [`Subscriber`] implementation [records an `Event`] or a
[set of `Value`s added to a `Span`], it can pass an `&mut Visit` to the
`record` method on the provided [`ValueSet`] or [`Event`]. This visitor
will then be used to record all the field-value pairs present on that
`Event` or `ValueSet`.

# Examples

A simple visitor that writes to a string might be implemented like so:
```
# extern crate tracing_core as tracing;
use std::fmt::{self, Write};
use tracing::field::{Value, Visit, Field};
pub struct StringVisitor<'a> {
    string: &'a mut String,
}

impl<'a> Visit for StringVisitor<'a> {
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        write!(self.string, "{} = {:?}; ", field.name(), value).unwrap();
    }
}
```
This visitor will format each recorded value using `fmt::Debug`, and
append the field name and formatted value to the provided string,
regardless of the type of the recorded value. When all the values have
been recorded, the `StringVisitor` may be dropped, allowing the string
to be printed or stored in some other data structure.

The `Visit` trait provides default implementations for `record_i64`,
`record_u64`, `record_bool`, `record_str`, and `record_error`, which simply
forward the recorded value to `record_debug`. Thus, `record_debug` is the
only method which a `Visit` implementation *must* implement. However,
visitors may override the default implementations of these functions in
order to implement type-specific behavior.

Additionally, when a visitor receives a value of a type it does not care
about, it is free to ignore those values completely. For example, a
visitor which only records numeric data might look like this:

```
# extern crate tracing_core as tracing;
# use std::fmt::{self, Write};
# use tracing::field::{Value, Visit, Field};
pub struct SumVisitor {
    sum: i64,
}

impl Visit for SumVisitor {
    fn record_i64(&mut self, _field: &Field, value: i64) {
       self.sum += value;
    }

    fn record_u64(&mut self, _field: &Field, value: u64) {
        self.sum += value as i64;
    }

    fn record_debug(&mut self, _field: &Field, _value: &dyn fmt::Debug) {
        // Do nothing
    }
}
```

This visitor (which is probably not particularly useful) keeps a running
sum of all the numeric values it records, and ignores all other values. A
more practical example of recording typed values is presented in
`examples/counters.rs`, which demonstrates a very simple metrics system
implemented using `tracing`.

<div class="example-wrap" style="display:inline-block">
<pre class="ignore" style="white-space:normal;font:inherit;">
<strong>Note</strong>: The <code>record_error</code> trait method is only
available when the Rust standard library is present, as it requires the
<code>std::error::Error</code> trait.
</pre></div>

[recorded]: Value::record
[`Subscriber`]: super::subscriber::Subscriber
[records an `Event`]: super::subscriber::Subscriber::event
[set of `Value`s added to a `Span`]: super::subscriber::Subscriber::record
[`Event`]: super::event::Event

**Methods:**

- `record_f64`: Visit a double-precision floating point value.
- `record_i64`: Visit a signed 64-bit integer value.
- `record_u64`: Visit an unsigned 64-bit integer value.
- `record_i128`: Visit a signed 128-bit integer value.
- `record_u128`: Visit an unsigned 128-bit integer value.
- `record_bool`: Visit a boolean value.
- `record_str`: Visit a string value.
- `record_bytes`: Visit a byte slice.
- `record_error`: Records a type implementing `Error`.
- `record_debug`: Visit a value implementing `fmt::Debug`.



## tracing_core::field::debug

*Function*

Wraps a type implementing `fmt::Debug` as a `Value` that can be
recorded using its `Debug` implementation.

```rust
fn debug<T>(t: T) -> DebugValue<T>
```



## tracing_core::field::display

*Function*

Wraps a type implementing `fmt::Display` as a `Value` that can be
recorded using its `Display` implementation.

```rust
fn display<T>(t: T) -> DisplayValue<T>
```



