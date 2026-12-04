**annotate_snippets > level > Level**

# Module: level::Level

## Contents

**Functions**

- [`message`](#message) - A text [`Element`][crate::Element] in a [`Group`][crate::Group]
- [`primary_title`](#primary_title) - For the primary, or root cause, [`Group`][crate::Group] (the first) in a [`Report`][crate::Report]
- [`secondary_title`](#secondary_title) - For any secondary, or context, [`Group`][crate::Group]s (subsequent) in a [`Report`][crate::Report]

---

## annotate_snippets::level::Level::message

*Function*

A text [`Element`][crate::Element] in a [`Group`][crate::Group]

<div class="warning">

Text passed to this function is allowed to be styled, as such all
text is considered "trusted input" and has no normalizations applied to
it. [`normalize_untrusted_str`](crate::normalize_untrusted_str) can be
used to normalize untrusted text before it is passed to this function.

</div>

```rust
fn message<impl Into<Cow<'a, str>>>(self: Self, text: impl Trait) -> Message<'a>
```



## annotate_snippets::level::Level::primary_title

*Function*

For the primary, or root cause, [`Group`][crate::Group] (the first) in a [`Report`][crate::Report]

See [`Group::with_title`][crate::Group::with_title]

<div class="warning">

Text passed to this function is considered "untrusted input", as such
all text is passed through a normalization function. Styled text is
not allowed to be passed to this function.

</div>

```rust
fn primary_title<impl Into<Cow<'a, str>>>(self: Self, text: impl Trait) -> Title<'a>
```



## annotate_snippets::level::Level::secondary_title

*Function*

For any secondary, or context, [`Group`][crate::Group]s (subsequent) in a [`Report`][crate::Report]

See [`Group::with_title`][crate::Group::with_title]

<div class="warning">

Text passed to this function is allowed to be styled, as such all
text is considered "trusted input" and has no normalizations applied to
it. [`normalize_untrusted_str`](crate::normalize_untrusted_str) can be
used to normalize untrusted text before it is passed to this function.

</div>

```rust
fn secondary_title<impl Into<Cow<'a, str>>>(self: Self, text: impl Trait) -> Title<'a>
```



