**bevy_diagnostic > frame_count**

# Module: frame_count

## Contents

**Structs**

- [`FrameCount`](#framecount) - Maintains a count of frames rendered since the start of the application.
- [`FrameCountPlugin`](#framecountplugin) - Adds frame counting functionality to Apps.

**Functions**

- [`update_frame_count`](#update_frame_count) - A system used to increment [`FrameCount`] with wrapping addition.

---

## bevy_diagnostic::frame_count::FrameCount

*Struct*

Maintains a count of frames rendered since the start of the application.

[`FrameCount`] is incremented during [`Last`], providing predictable
behavior: it will be 0 during the first update, 1 during the next, and so forth.

# Overflows

[`FrameCount`] will wrap to 0 after exceeding [`u32::MAX`]. Within reasonable
assumptions, one may exploit wrapping arithmetic to determine the number of frames
that have elapsed between two observations – see [`u32::wrapping_sub()`].

**Tuple Struct**: `(u32)`

**Traits:** Eq, Copy, Resource

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_diagnostic::frame_count::FrameCountPlugin

*Struct*

Adds frame counting functionality to Apps.

**Unit Struct**

**Trait Implementations:**

- **Plugin**
  - `fn build(self: &Self, app: & mut App)`
- **Default**
  - `fn default() -> Self`



## bevy_diagnostic::frame_count::update_frame_count

*Function*

A system used to increment [`FrameCount`] with wrapping addition.

See [`FrameCount`] for more details.

```rust
fn update_frame_count(frame_count: ResMut<FrameCount>)
```



