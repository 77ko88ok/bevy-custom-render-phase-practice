**tracing_core > callsite**

# Module: callsite

## Contents

**Structs**

- [`DefaultCallsite`](#defaultcallsite) - A default [`Callsite`] implementation.
- [`Identifier`](#identifier) - Uniquely identifies a [`Callsite`]

**Functions**

- [`rebuild_interest_cache`](#rebuild_interest_cache) - Clear and reregister interest on every [`Callsite`]
- [`register`](#register) - Register a new [`Callsite`] with the global registry.

**Traits**

- [`Callsite`](#callsite) - Trait implemented by callsites.

---

## tracing_core::callsite::Callsite

*Trait*

Trait implemented by callsites.

These functions are only intended to be called by the callsite registry, which
correctly handles determining the common interest between all subscribers.

See the [module-level documentation](crate::callsite) for details on
callsites.

**Methods:**

- `set_interest`: Sets the [`Interest`] for this callsite.
- `metadata`: Returns the [metadata] associated with the callsite.



## tracing_core::callsite::DefaultCallsite

*Struct*

A default [`Callsite`] implementation.

**Methods:**

- `fn new(meta: &'static Metadata<'static>) -> Self` - Returns a new `DefaultCallsite` with the specified `Metadata`.
- `fn register(self: &'static Self) -> Interest` - Registers this callsite with the global callsite registry.
- `fn interest(self: &'static Self) -> Interest` - Returns the callsite's cached `Interest`, or registers it for the

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Callsite**
  - `fn set_interest(self: &Self, interest: Interest)`
  - `fn metadata(self: &Self) -> &Metadata<'static>`



## tracing_core::callsite::Identifier

*Struct*

Uniquely identifies a [`Callsite`]

Two `Identifier`s are equal if they both refer to the same callsite.

[`Callsite`]: super::callsite::Callsite

**Tuple Struct**: `()`

**Traits:** Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Identifier) -> bool`
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`



## tracing_core::callsite::rebuild_interest_cache

*Function*

Clear and reregister interest on every [`Callsite`]

This function is intended for runtime reconfiguration of filters on traces
when the filter recalculation is much less frequent than trace events are.
The alternative is to have the [`Subscriber`] that supports runtime
reconfiguration of filters always return [`Interest::sometimes()`] so that
[`enabled`] is evaluated for every event.

This function will also re-compute the global maximum level as determined by
the [`max_level_hint`] method. If a [`Subscriber`]
implementation changes the value returned by its `max_level_hint`
implementation at runtime, then it **must** call this function after that
value changes, in order for the change to be reflected.

See the [documentation on callsite interest caching][cache-docs] for
additional information on this function's usage.

[`max_level_hint`]: super::subscriber::Subscriber::max_level_hint
[`Callsite`]: super::callsite::Callsite
[`enabled`]: super::subscriber::Subscriber#tymethod.enabled
[`Interest::sometimes()`]: super::subscriber::Interest::sometimes
[`Subscriber`]: super::subscriber::Subscriber
[cache-docs]: crate::callsite#rebuilding-cached-interest

```rust
fn rebuild_interest_cache()
```



## tracing_core::callsite::register

*Function*

Register a new [`Callsite`] with the global registry.

This should be called once per callsite after the callsite has been
constructed.

See the [documentation on callsite registration][reg-docs] for details
on the global callsite registry.

[`Callsite`]: crate::callsite::Callsite
[reg-docs]: crate::callsite#registering-callsites

```rust
fn register(callsite: &'static dyn Callsite)
```



