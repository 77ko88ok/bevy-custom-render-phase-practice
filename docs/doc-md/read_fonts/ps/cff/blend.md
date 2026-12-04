**read_fonts > ps > cff > blend**

# Module: ps::cff::blend

## Contents

**Structs**

- [`BlendState`](#blendstate) - State for processing the blend operator for DICTs and charstrings.

---

## read_fonts::ps::cff::blend::BlendState

*Struct*

State for processing the blend operator for DICTs and charstrings.

To avoid allocation, scalars are computed on demand but this can be
prohibitively expensive in charstrings where blends are applied to
large numbers of elements. To amortize the cost, a fixed number of
precomputed scalars are stored internally and the overflow is computed
as needed.

The `MAX_PRECOMPUTED_SCALARS` constant determines the size of the
internal buffer (currently 16).

See <https://learn.microsoft.com/en-us/typography/opentype/spec/cff2charstr#45-variation-data-operators>

**Generic Parameters:**
- 'a

**Methods:**

- `fn new(store: ItemVariationStore<'a>, coords: &'a [F2Dot14], store_index: u16) -> Result<Self, Error>`
- `fn set_store_index(self: & mut Self, store_index: u16) -> Result<(), Error>` - Sets the active variation store index.
- `fn region_count(self: &Self) -> Result<usize, Error>` - Returns the number of variation regions for the currently active
- `fn scalars(self: &Self) -> Result<impl Trait, Error>` - Returns an iterator yielding scalars for each variation region of



