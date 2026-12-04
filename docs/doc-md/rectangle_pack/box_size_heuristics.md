**rectangle_pack > box_size_heuristics**

# Module: box_size_heuristics

## Contents

**Functions**

- [`volume_heuristic`](#volume_heuristic) - The volume of the box

**Type Aliases**

- [`BoxSizeHeuristicFn`](#boxsizeheuristicfn) - Incoming boxes are places into the smallest hole that will fit them.

---

## rectangle_pack::box_size_heuristics::BoxSizeHeuristicFn

*Type Alias*: `dyn Fn`

Incoming boxes are places into the smallest hole that will fit them.

"small" vs. "large" is based on the heuristic function.

A larger heuristic means that the box is larger.



## rectangle_pack::box_size_heuristics::volume_heuristic

*Function*

The volume of the box

```rust
fn volume_heuristic(whd: crate::width_height_depth::WidthHeightDepth) -> u128
```



