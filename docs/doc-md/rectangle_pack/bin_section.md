**rectangle_pack > bin_section**

# Module: bin_section

## Contents

**Structs**

- [`BinSection`](#binsection) - A rectangular section within a target bin that takes up one or more layers

**Enums**

- [`BinSectionError`](#binsectionerror) - An error while attempting to place a rectangle within a bin section;

**Functions**

- [`contains_smallest_box`](#contains_smallest_box) - Select the container that has the smallest box.

**Type Aliases**

- [`ComparePotentialContainersFn`](#comparepotentialcontainersfn) - Given two sets of containers, which of these is the more suitable for our packing.

---

## rectangle_pack::bin_section::BinSection

*Struct*

A rectangular section within a target bin that takes up one or more layers

**Methods:**

- `fn try_place(self: &Self, incoming: &RectToInsert, container_comparison_fn: &ComparePotentialContainersFn, heuristic_fn: &BoxSizeHeuristicFn) -> Result<(PackedLocation, [BinSection; 3]), BinSectionError>` - See if a `LayeredRect` can fit inside of this BinSection.
- `fn new(x: u32, y: u32, z: u32, whd: WidthHeightDepth) -> Self` - Create a new BinSection
- `fn overlaps(self: &Self, other: &Self) -> bool` - Whether or not two bin sections overlap each other.

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Default**
  - `fn default() -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## rectangle_pack::bin_section::BinSectionError

*Enum*

An error while attempting to place a rectangle within a bin section;

**Variants:**
- `PlacementWiderThanBinSection`
- `PlacementTallerThanBinSection`
- `PlacementDeeperThanBinSection`



## rectangle_pack::bin_section::ComparePotentialContainersFn

*Type Alias*: `dyn Fn`

Given two sets of containers, which of these is the more suitable for our packing.

Useful when we're determining how to split up the remaining volume/area of a box/rectangle.

For example - we might deem it best to cut the remaining region vertically, or horizontally,
or along the Z-axis.

This decision is based on the more suitable contains heuristic. We determine all 6 possible
ways to divide up remaining space, sort them using the more suitable contains heuristic function
and choose the best one.

Ordering::Greater means the first set of containers is better.
Ordering::Less means the second set of containers is better.



## rectangle_pack::bin_section::contains_smallest_box

*Function*

Select the container that has the smallest box.

If there is a tie on the smallest boxes, select whichever also has the second smallest box.

```rust
fn contains_smallest_box(container1: [crate::width_height_depth::WidthHeightDepth; 3], container2: [crate::width_height_depth::WidthHeightDepth; 3], heuristic: &crate::BoxSizeHeuristicFn) -> core::cmp::Ordering
```



