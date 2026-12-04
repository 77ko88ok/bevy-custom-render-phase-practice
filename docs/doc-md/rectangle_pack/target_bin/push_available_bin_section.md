**rectangle_pack > target_bin > push_available_bin_section**

# Module: target_bin::push_available_bin_section

## Contents

**Enums**

- [`PushBinSectionError`](#pushbinsectionerror) - An error while attempting to push a [`BinSection`] into the remaining bin sections of a

---

## rectangle_pack::target_bin::push_available_bin_section::PushBinSectionError

*Enum*

An error while attempting to push a [`BinSection`] into the remaining bin sections of a
[`TargetBin`].

**Variants:**
- `OutOfBounds(crate::bin_section::BinSection)` - Attempted to push a [`BinSection`] that is not fully contained by the bin.
- `Overlaps{ remaining_section: crate::bin_section::BinSection, new_section: crate::bin_section::BinSection }` - Attempted to push a [`BinSection`] that overlaps another empty bin section.



