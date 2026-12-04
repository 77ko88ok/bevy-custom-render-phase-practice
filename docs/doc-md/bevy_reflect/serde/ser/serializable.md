**bevy_reflect > serde > ser > serializable**

# Module: serde::ser::serializable

## Contents

**Enums**

- [`Serializable`](#serializable) - A type-erased serializable value.

---

## bevy_reflect::serde::ser::serializable::Serializable

*Enum*

A type-erased serializable value.

**Generic Parameters:**
- 'a

**Variants:**
- `Owned(alloc::boxed::Box<dyn erased_serde::Serialize>)` - An owned serializable value.
- `Borrowed(&'a dyn erased_serde::Serialize)` - An immutable reference to a serializable value.

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



