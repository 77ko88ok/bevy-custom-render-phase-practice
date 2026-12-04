**guillotiere > allocator**

# Module: allocator

## Contents

**Structs**

- [`AllocId`](#allocid) - ID referring to an allocated rectangle.
- [`Allocation`](#allocation)
- [`AllocatorOptions`](#allocatoroptions) - Options to tweak the behavior of the atlas allocator.
- [`AtlasAllocator`](#atlasallocator) - A dynamic texture atlas allocator using the guillotine algorithm.
- [`Change`](#change)
- [`ChangeList`](#changelist)
- [`SimpleAtlasAllocator`](#simpleatlasallocator) - A simpler atlas allocator implementation that can allocate rectangles but not deallocate them.

**Enums**

- [`NodeKind`](#nodekind)

**Constants**

- [`DEFAULT_OPTIONS`](#default_options)

---

## guillotiere::allocator::AllocId

*Struct*

ID referring to an allocated rectangle.

**Tuple Struct**: `()`

**Methods:**

- `fn serialize(self: &Self) -> u32`
- `fn deserialize(bytes: u32) -> Self`

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## guillotiere::allocator::Allocation

*Struct*

**Fields:**
- `id: AllocId`
- `rectangle: crate::Rectangle`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## guillotiere::allocator::AllocatorOptions

*Struct*

Options to tweak the behavior of the atlas allocator.

**Fields:**
- `alignment: crate::Size` - Round the rectangle sizes up to a multiple of this value.
- `small_size_threshold: i32` - Value below which a size is considered small.
- `large_size_threshold: i32` - Value above which a size is considered large.

**Traits:** Eq, Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## guillotiere::allocator::AtlasAllocator

*Struct*

A dynamic texture atlas allocator using the guillotine algorithm.

The guillotine algorithm is assisted by a data structure that keeps track of
neighboring rectangles to provide fast deallocation and coalescing.

## Goals

Coalescing free rectangles, in the context of dynamic atlas allocation can be
prohibitively expensive under real-time constraints if the algorithm needs to
visit a large amount of free rectangles to find merge candidates.

This implementation proposes a compromise with fast (constant time) search
for merge candidates at the expense of some (constant time) bookkeeping overhead
when allocating and removing rectangles and imperfect defragmentation (see the
"Limitations" section below.

The subdivision scheme uses the worst fit variant of the guillotine algorithm
for its simplicity and CPU efficiency.

## The data structure

We maintain a tree with allocated and free rectangles as leaf nodes and
containers as non-leaf nodes.

The direct children of a Containers's form an ordered horizontal or vertical
sequence of rectangles that cover exactly their parent container's area.

For example, a subdivision such as this one:

```ascii
+-----------+----------+---+---+--+---------+---+
|           |          | C | D |E | F       | G |
|           |          +---+---+--+---------+---+
|     A     |    B     |                        |
|           |          |           H            |
|           |          |                        |
+------+----+----------+-+----------------------+
|      |        J        |                      |
|  I   +-----------------+          L           |
|      |        K        |                      |
+------+-----------------+----------------------+
```

Would have a tree of the form:

```ascii

 Tree                | Layout
---------------------+------------
                     |
          #          |
          |          |
     +----+----+. . .|. vertical
     |         |     |
     #         #     |
     |         |     |
   +-+-+ . . +-+-+. .|. horizontal
   | | |     | | |   |
   A B #     I # L   |
       |       |     |
     +-+-+ . +-+-+. .|. vertical
     |   |   |   |   |
     #   H   J   K   |
     |               |
 +-+-+-+-+. . . . . .|. horizontal
 | | | | |           |
 C D E F G           |
```

Where container nodes are represented with "#".

Note that if a horizontal container is the direct child of another
horizontal container, we can merge the two into a single horizontal
sequence.
We use this property to always keep the tree in its simplest form.
In practice this means that the orientation of a container is always
the opposite of the orientation of its parent, if any.

The goal of this data structure is to quickly find neighboring free
rectangles that can be coalesced into fewer rectangles.
This structure guarantees that two consecutive children of the same
container, if both rectangles are free, can be coalesced into a single
one.

An important thing to note about this tree structure is that we only
use it to visit neighbor and parent nodes. As a result we don't care
about whether the tree is balanced, although flat sequences of children
tend to offer more opportunity for coalescing than deeply nested structures
Either way, the cost of finding potential merges is the same because
each node stores the indices of their siblings, and we never have to
traverse any global list of free rectangle nodes.

### Merging siblings

As soon as two consecutive sibling nodes are marked as "free", they are coalesced
into a single node.

In the example below, we just deallocated the rectangle `B`, which is a sibling of
`A` which is free and `C` which is still allocated. `A` and `B` are merged and this
change is reflected on the tree as shown below:

```ascii
+---+---+---+         #               +-------+---+         #
|   |   |///|         |               |       |///|         |
| A | B |/C/|     +---+---+           | AB    |/C/|     +---+---+
|   |   |///|     |       |           |       |///|     |       |
+---+---+---+     #       D           +-------+---+     #       D
| D         |     |            ->     | D         |     |
|           |   +-+-+                 |           |   +-+-+
|           |   | | |                 |           |   |   |
+-----------+   A B C                 +-----------+   AB  C
```

### Merging unique children with their parents

In the previous example `C` was an allocated slot. Let's now deallocate it:

```ascii
+-------+---+         #               +-----------+         #                 #
|       |   |         |               |           |         |                 |
| AB    | C |     +---+---+           | ABC       |     +---+---+         +---+---+
|       |   |     |       |           |           |     |       |         |       |
+-------+---+     #       D           +-----------+     #       D        ABC      D
| D         |     |            ->     | D         |     |           ->
|           |   +-+-+                 |           |     +
|           |   |   |                 |           |     |
+-----------+   AB  C                 +-----------+    ABC
```

Deallocating `C` allowed it to merge with the free rectangle `AB`, making the
resulting node `ABC` the only child of its parent container. As a result the
node `ABC` was lifted up the tree to replace its parent.

In this example, assuming `D` to also be a free rectangle, `ABC` and `D` would
be immediately merged and the resulting node `ABCD`, also being only child of
its parent container, would replace its parent, turning the tree into a single
node `ABCD`.

### Limitations

This strategy can miss some opportunities for coalescing free rectangles
when the two sibling containers are split exactly the same way.

For example:

```ascii
+---------+------+
|    A    |  B   |
|         |      |
+---------+------+
|    C    |  D   |
|         |      |
+---------+------+
```

Could be the result of either a vertical followed with two horizontal splits,
or an horizontal then two vertical splits.

```ascii
 Tree            | Layout             Tree            | Layout
-----------------+------------       -----------------+------------
        #        |                           #        |
        |        |                           |        |
    +---+---+ . .|. Vertical             +---+---+ . .|. Horizontal
    |       |    |                       |       |    |
    #       #    |               or      #       #    |
    |       |    |                       |       |    |
  +-+-+ . +-+-+ .|. Horizontal         +-+-+ . +-+-+ .|. Vertical
  |   |   |   |  |                     |   |   |   |  |
  A   B   C   D  |                     A   C   B   D  |
```

In the former case A can't be merged with C nor B with D because they are not siblings.

For a lot of workloads it is rather rare for two consecutive sibling containers to be
subdivided exactly the same way. In this situation losing the ability to merge rectangles
that aren't under the same container is good compromise between the CPU cost of coalescing
and the fragmentation of the atlas.

This algorithm is, however, not the best solution for very "structured" grid-like
subdivision patterns where the ability to merge across containers would have provided
frequent defragmentation opportunities.

**Methods:**

- `fn new(size: Size) -> Self` - Create an atlas allocator.
- `fn with_options(size: Size, options: &AllocatorOptions) -> Self` - Create an atlas allocator with the provided options.
- `fn size(self: &Self) -> Size` - The total size of the atlas.
- `fn allocate(self: & mut Self, requested_size: Size) -> Option<Allocation>` - Allocate a rectangle in the atlas.
- `fn deallocate(self: & mut Self, node_id: AllocId)` - Deallocate a rectangle in the atlas.
- `fn is_empty(self: &Self) -> bool`
- `fn clear(self: & mut Self)` - Drop all rectangles, clearing the atlas to its initial state.
- `fn reset(self: & mut Self, size: Size, options: &AllocatorOptions)` - Clear the allocator and reset its size and options.
- `fn rearrange(self: & mut Self) -> ChangeList` - Recompute the allocations in the atlas and returns a list of the changes.
- `fn resize_and_rearrange(self: & mut Self, new_size: Size) -> ChangeList` - Identical to `AtlasAllocator::rearrange`, also allowing to change the size of the atlas.
- `fn grow(self: & mut Self, new_size: Size)` - Resize the atlas without changing the allocations.
- `fn for_each_free_rectangle<F>(self: &Self, callback: F)` - Invoke a callback for each free rectangle in the atlas.
- `fn for_each_allocated_rectangle<F>(self: &Self, callback: F)` - Invoke a callback for each allocated rectangle in the atlas.

**Trait Implementations:**

- **Index**
  - `fn index(self: &Self, index: AllocId) -> &Rectangle`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## guillotiere::allocator::Change

*Struct*

**Fields:**
- `old: Allocation`
- `new: Allocation`

**Traits:** Copy

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## guillotiere::allocator::ChangeList

*Struct*

**Fields:**
- `changes: alloc::vec::Vec<Change>`
- `failures: alloc::vec::Vec<Allocation>`

**Methods:**

- `fn empty() -> Self`

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## guillotiere::allocator::DEFAULT_OPTIONS

*Constant*: `AllocatorOptions`



## guillotiere::allocator::NodeKind

*Enum*

**Variants:**
- `Container`
- `Alloc`
- `Free`
- `Unused`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## guillotiere::allocator::SimpleAtlasAllocator

*Struct*

A simpler atlas allocator implementation that can allocate rectangles but not deallocate them.

**Methods:**

- `fn new(size: Size) -> Self` - Create a simple atlas allocator with default options.
- `fn with_options(size: Size, options: &AllocatorOptions) -> Self` - Create a simple atlas allocator with the provided options.
- `fn clear(self: & mut Self)` - Drop all rectangles, clearing the atlas to its initial state.
- `fn reset(self: & mut Self, size: Size, options: &AllocatorOptions)` - Clear the allocator and reset its size and options.
- `fn is_empty(self: &Self) -> bool`
- `fn size(self: &Self) -> Size` - The total size of the atlas.
- `fn allocate(self: & mut Self, requested_size: Size) -> Option<Rectangle>` - Allocate a rectangle in the atlas.
- `fn grow(self: & mut Self, new_size: Size)` - Resize the atlas without changing the allocations.
- `fn init_from_allocator(self: & mut Self, src: &AtlasAllocator)` - Initialize this simple allocator with the content of an atlas allocator.



