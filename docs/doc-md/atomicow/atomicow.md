**atomicow**

# Module: atomicow

## Contents

**Enums**

- [`CowArc`](#cowarc) - Much like a [`Cow`](std::borrow::Cow), but owned values are [`Arc`]-ed to make clones cheap.

---

## atomicow::CowArc

*Enum*

Much like a [`Cow`](std::borrow::Cow), but owned values are [`Arc`]-ed to make clones cheap.
This should be used for values that are cloned for use across threads and change rarely (if
ever).

This also makes an opinionated tradeoff by adding a [`CowArc::Static`] and implementing
`From<&'static T>` instead of `From<'a T>`. This preserves the static context and prevents
conversion to [`CowArc::Owned`] in cases where a reference is known to be static. This is an
optimization that prevents allocations and atomic ref-counting.

This means that static references should prefer [`CowArc::from`] or [`CowArc::Static`] and
non-static references must use [`CowArc::Borrowed`].

**Generic Parameters:**
- 'a
- T

**Variants:**
- `Borrowed(&'a T)` - A borrowed value.
- `Static(&'static T)` - A static value reference.
- `Owned(alloc::sync::Arc<T>)` - An owned [`Arc`]-ed value.

**Methods:**

- `fn as_static(self: Self) -> Self` - Indicates this [`CowArc`] should have a static lifetime.
- `fn new_owned(value: T) -> Self` - Creates a new [`CowArc::Owned`] from a value.
- `fn new_owned_from_arc<impl Into<Arc<T>>>(value: impl Trait) -> Self` - Creates a new [`CowArc::Owned`] from an [`Arc`]-like value.
- `fn into_owned(self: Self) -> CowArc<'static, T>` - Converts this into an "owned" value.
- `fn clone_owned(self: &Self) -> CowArc<'static, T>` - Clones into an owned [`CowArc<'static>`].

**Traits:** Eq

**Trait Implementations:**

- **From**
  - `fn from(value: String) -> Self`
- **Default**
  - `fn default() -> Self`
- **From**
  - `fn from(value: Arc<T>) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> core::cmp::Ordering`
- **Display**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **AsRef**
  - `fn as_ref(self: &Self) -> &T`
- **From**
  - `fn from(value: &'static str) -> Self`
- **From**
  - `fn from(value: &'static T) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self` - Returns an empty [`Path`], wrapped in [`CowArc::Static`].
- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Borrow**
  - `fn borrow(self: &Self) -> &T`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<core::cmp::Ordering>`
- **From**
  - `fn from(value: PathBuf) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut core::fmt::Formatter) -> core::fmt::Result`
- **From**
  - `fn from(value: &'a String) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`



