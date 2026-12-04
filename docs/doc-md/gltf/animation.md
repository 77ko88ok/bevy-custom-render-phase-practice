**gltf > animation**

# Module: animation

## Contents

**Modules**

- [`iter`](#iter) - Iterators.
- [`util`](#util) - Utility functions.

**Structs**

- [`Animation`](#animation) - A keyframe animation.
- [`Channel`](#channel) - Targets an animation's sampler at a node's property.
- [`Sampler`](#sampler) - Defines a keyframe graph (but not its target).
- [`Target`](#target) - The node and TRS property that an animation channel targets.

---

## gltf::animation::Animation

*Struct*

A keyframe animation.

**Generic Parameters:**
- 'a

**Methods:**

- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn channels(self: &Self) -> iter::Channels<'a>` - Returns an `Iterator` over the animation channels.
- `fn name(self: &Self) -> Option<&'a str>` - Optional user-defined name for this object.
- `fn samplers(self: &Self) -> iter::Samplers<'a>` - Returns an `Iterator` over the animation samplers.
- `fn extensions(self: &Self) -> Option<&Map<String, Value>>` - Returns extension data unknown to this crate version.
- `fn extension_value(self: &Self, ext_name: &str) -> Option<&Value>` - Queries extension data unknown to this crate version.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::Channel

*Struct*

Targets an animation's sampler at a node's property.

**Generic Parameters:**
- 'a

**Methods:**

- `fn animation(self: &Self) -> Animation<'a>` - Returns the parent `Animation` struct.
- `fn sampler(self: &Self) -> Sampler<'a>` - Returns the sampler in this animation used to compute the value for the
- `fn target(self: &Self) -> Target<'a>` - Returns the node and property to target.
- `fn reader<'s, F>(self: &Self, get_buffer_data: F) -> Reader<'a, 's, F>` - Constructs an animation channel reader.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn index(self: &Self) -> usize` - Returns the internal JSON index.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::Sampler

*Struct*

Defines a keyframe graph (but not its target).

**Generic Parameters:**
- 'a

**Methods:**

- `fn animation(self: &Self) -> Animation<'a>` - Returns the parent `Animation` struct.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn index(self: &Self) -> usize` - Returns the internal JSON index.
- `fn input(self: &Self) -> accessor::Accessor<'a>` - Returns the accessor containing the keyframe input values (e.g. time).
- `fn interpolation(self: &Self) -> Interpolation` - Returns the keyframe interpolation algorithm.
- `fn output(self: &Self) -> accessor::Accessor<'a>` - Returns the accessor containing the keyframe output values.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## gltf::animation::Target

*Struct*

The node and TRS property that an animation channel targets.

**Generic Parameters:**
- 'a

**Methods:**

- `fn animation(self: &Self) -> Animation<'a>` - Returns the parent `Animation` struct.
- `fn extras(self: &Self) -> &'a json::Extras` - Optional application specific data.
- `fn node(self: &Self) -> scene::Node<'a>` - Returns the target node.
- `fn property(self: &Self) -> Property` - Returns the node's property to modify or the 'weights' of the morph

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## Module: iter

Iterators.



## Module: util

Utility functions.



