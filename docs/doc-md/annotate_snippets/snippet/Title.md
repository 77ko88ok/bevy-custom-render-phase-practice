**annotate_snippets > snippet > Title**

# Module: snippet::Title

## Contents

**Functions**

- [`id`](#id) - The category for this [`Report`]

---

## annotate_snippets::snippet::Title::id

*Function*

The category for this [`Report`]

Useful for looking searching for more information to resolve the diagnostic.

<div class="warning">

Text passed to this function is considered "untrusted input", as such
all text is passed through a normalization function. Styled text is
not allowed to be passed to this function.

</div>

```rust
fn id<impl Into<Cow<'a, str>>>(self: Self, id: impl Trait) -> Self
```



