**rectangle_pack > grouped_rects_to_place**

# Module: grouped_rects_to_place

## Contents

**Structs**

- [`GroupedRectsToPlace`](#groupedrectstoplace) - Groups of rectangles that need to be placed into bins.

---

## rectangle_pack::grouped_rects_to_place::GroupedRectsToPlace

*Struct*

Groups of rectangles that need to be placed into bins.

When placing groups a heuristic is used to determine which groups are the largest.
Larger groups are placed first.

A group's heuristic is computed by calculating the heuristic of all of the rectangles inside
the group and then summing them.

**Generic Parameters:**
- RectToPlaceId
- GroupId

**Methods:**

- `fn new() -> Self` - Create a new `LayeredRectGroups`
- `fn push_rect(self: & mut Self, inbound_id: RectToPlaceId, group_ids: Option<Vec<GroupId>>, inbound: RectToInsert)` - Push one or more rectangles

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



