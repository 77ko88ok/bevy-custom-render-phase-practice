**fontique > collection > query > Query**

# Module: collection::query::Query

## Contents

**Functions**

- [`matches_with`](#matches_with) - Invokes the given callback with all fonts that match the current
- [`set_attributes`](#set_attributes) - Sets the primary attributes to match against.
- [`set_families`](#set_families) - Sets the ordered sequence of families to match against.

---

## fontique::collection::query::Query::matches_with

*Function*

Invokes the given callback with all fonts that match the current
settings.

Return [`QueryStatus::Stop`] to end iterating over the matching
fonts or [`QueryStatus::Continue`] to continue iterating.

```rust
fn matches_with<impl FnMut(&QueryFont) -> QueryStatus>(self: & mut Self, f: impl Trait)
```



## fontique::collection::query::Query::set_attributes

*Function*

Sets the primary attributes to match against.

```rust
fn set_attributes(self: & mut Self, attributes: Attributes)
```



## fontique::collection::query::Query::set_families

*Function*

Sets the ordered sequence of families to match against.

```rust
fn set_families<'f, I>(self: & mut Self, families: I)
```



