**skrifa > variation**

# Module: variation

## Contents

**Structs**

- [`Axis`](#axis) - Axis of variation in a variable font.
- [`AxisCollection`](#axiscollection) - Collection of axes in a variable font.
- [`NamedInstance`](#namedinstance) - Named instance of a variation.
- [`NamedInstanceCollection`](#namedinstancecollection) - Collection of named instances in a variable font.

---

## skrifa::variation::Axis

*Struct*

Axis of variation in a variable font.

In variable fonts, an axis usually refers to a single aspect of a
typeface's design that can be altered by the user.

See <https://fonts.google.com/knowledge/glossary/axis_in_variable_fonts>

**Methods:**

- `fn tag(self: &Self) -> Tag` - Returns the tag that identifies the axis.
- `fn index(self: &Self) -> usize` - Returns the index of the axis in its owning collection.
- `fn name_id(self: &Self) -> StringId` - Returns the localized string identifier for the name of the axis.
- `fn is_hidden(self: &Self) -> bool` - Returns true if the axis should be hidden in user interfaces.
- `fn min_value(self: &Self) -> f32` - Returns the minimum value of the axis.
- `fn default_value(self: &Self) -> f32` - Returns the default value of the axis.
- `fn max_value(self: &Self) -> f32` - Returns the maximum value of the axis.
- `fn normalize(self: &Self, coord: f32) -> NormalizedCoord` - Returns a normalized coordinate for the given user coordinate.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::variation::AxisCollection

*Struct*

Collection of axes in a variable font.

Converts user ([fvar](https://learn.microsoft.com/en-us/typography/opentype/spec/fvar))
locations to normalized locations. See [`Self::location`].

See the [`Axis`] type for more detail.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new axis collection from the given font.
- `fn len(self: &Self) -> usize` - Returns the number of variation axes in the font.
- `fn is_empty(self: &Self) -> bool` - Returns true if the collection is empty.
- `fn get(self: &Self, index: usize) -> Option<Axis>` - Returns the axis at the given index.
- `fn get_by_tag(self: &Self, tag: Tag) -> Option<Axis>` - Returns the axis with the given tag.
- `fn location<I>(self: &Self, settings: I) -> Location` - Given an iterator of variation settings in user space, computes an
- `fn location_to_slice<I>(self: &Self, settings: I, location: & mut [NormalizedCoord])` - Given an iterator of variation settings in user space, computes an
- `fn filter<I>(self: &Self, settings: I) -> impl Trait` - Given an iterator of variation settings in user space, returns a
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the axes in the collection.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::variation::NamedInstance

*Struct*

Named instance of a variation.

A set of fixed axis positions selected by the type designer and assigned a
name.

See <https://fonts.google.com/knowledge/glossary/instance>

**Generic Parameters:**
- 'a

**Methods:**

- `fn subfamily_name_id(self: &Self) -> StringId` - Returns the string identifier for the subfamily name of the instance.
- `fn postscript_name_id(self: &Self) -> Option<StringId>` - Returns the string identifier for the PostScript name of the instance.
- `fn user_coords(self: &Self) -> impl Trait` - Returns an iterator over the ordered sequence of user space coordinates
- `fn location(self: &Self) -> Location` - Computes a location in normalized variation space for this instance.
- `fn location_to_slice(self: &Self, location: & mut [NormalizedCoord])` - Computes a location in normalized variation space for this instance and

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



## skrifa::variation::NamedInstanceCollection

*Struct*

Collection of named instances in a variable font.

See the [`NamedInstance`] type for more detail.

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(font: &FontRef<'a>) -> Self` - Creates a new instance collection from the given font.
- `fn len(self: &Self) -> usize` - Returns the number of instances in the collection.
- `fn is_empty(self: &Self) -> bool` - Returns true if the collection is empty.
- `fn get(self: &Self, index: usize) -> Option<NamedInstance<'a>>` - Returns the instance at the given index.
- `fn iter(self: &Self) -> impl Trait` - Returns an iterator over the instances in the collection.

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`



