**rectangle_pack > target_bin**

# Module: target_bin

## Contents

**Structs**

- [`TargetBin`](#targetbin) - A bin that we'd like to play our incoming rectangles into

---

## rectangle_pack::target_bin::TargetBin

*Struct*

A bin that we'd like to play our incoming rectangles into

**Methods:**

- `fn new(max_width: u32, max_height: u32, max_depth: u32) -> Self`
- `fn available_bin_sections(self: &Self) -> &Vec<BinSection>` - The free [`BinSection`]s within the [`TargetBin`] that rectangles can still be placed into.
- `fn remove_filled_section(self: & mut Self, idx: usize)` - Remove the section that was just split by a placed rectangle.
- `fn add_new_sections(self: & mut Self, new_sections: [BinSection; 3])` - When a section is filled it gets split into three new sections.
- `fn push_available_bin_section(self: & mut Self, bin_section: BinSection) -> Result<(), PushBinSectionError>` - Push a [`BinSection`] to the list of remaining [`BinSection`]'s that rectangles can be
- `fn push_available_bin_section_unchecked(self: & mut Self, bin_section: BinSection)` - Push a [`BinSection`] to the list of remaining [`BinSection`]'s that rectangles can be
- `fn coalesce_available_sections(_bin_section_index: usize, _compare_to_indices: Range<usize>)` - Over time as you use [`TargetBin.push_available_bin_section`] to return remove packed

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



