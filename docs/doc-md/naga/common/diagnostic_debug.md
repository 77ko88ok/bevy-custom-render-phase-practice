**naga > common > diagnostic_debug**

# Module: common::diagnostic_debug

## Contents

**Structs**

- [`DiagnosticDebug`](#diagnosticdebug) - A wrapper for displaying Naga IR terms in debugging output.

**Traits**

- [`ForDebug`](#fordebug)
- [`ForDebugWithTypes`](#fordebugwithtypes)

---

## naga::common::diagnostic_debug::DiagnosticDebug

*Struct*

A wrapper for displaying Naga IR terms in debugging output.

This is like [`DiagnosticDisplay`], but requires weaker context
and produces correspondingly lower-fidelity output. For example,
this cannot show the override names for override-sized array
lengths.

[`DiagnosticDisplay`]: super::DiagnosticDisplay

**Generic Parameters:**
- T

**Tuple Struct**: `(T)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## naga::common::diagnostic_debug::ForDebug

*Trait*

**Methods:**

- `for_debug`: Format this type using [`core::fmt::Debug`].



## naga::common::diagnostic_debug::ForDebugWithTypes

*Trait*

**Methods:**

- `for_debug`: Format this type using [`core::fmt::Debug`].



