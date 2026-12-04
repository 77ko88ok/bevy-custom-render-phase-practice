**ntapi > ntgdi**

# Module: ntgdi

## Contents

**Structs**

- [`GDI_HANDLE_ENTRY`](#gdi_handle_entry)
- [`GDI_HANDLE_ENTRY_Owner_s`](#gdi_handle_entry_owner_s)
- [`GDI_SHARED_MEMORY`](#gdi_shared_memory)

**Unions**

- [`GDI_HANDLE_ENTRY_Owner`](#gdi_handle_entry_owner)
- [`GDI_HANDLE_ENTRY_u`](#gdi_handle_entry_u)

**Functions**

- [`GDI_CLIENT_TYPE_FROM_HANDLE`](#gdi_client_type_from_handle)
- [`GDI_CLIENT_TYPE_FROM_UNIQUE`](#gdi_client_type_from_unique)
- [`GDI_HANDLE_ALTTYPE`](#gdi_handle_alttype)
- [`GDI_HANDLE_INDEX`](#gdi_handle_index)
- [`GDI_HANDLE_STOCK`](#gdi_handle_stock)
- [`GDI_HANDLE_TYPE`](#gdi_handle_type)
- [`GDI_MAKE_HANDLE`](#gdi_make_handle)

**Constants**

- [`GDI_ALTTYPE_1`](#gdi_alttype_1)
- [`GDI_ALTTYPE_2`](#gdi_alttype_2)
- [`GDI_ALTTYPE_3`](#gdi_alttype_3)
- [`GDI_BMFD_TYPE`](#gdi_bmfd_type)
- [`GDI_BRUSH_TYPE`](#gdi_brush_type)
- [`GDI_CACHE_TYPE`](#gdi_cache_type)
- [`GDI_CLIENTOBJ_TYPE`](#gdi_clientobj_type)
- [`GDI_CLIENT_ALTDC_TYPE`](#gdi_client_altdc_type)
- [`GDI_CLIENT_BITMAP_TYPE`](#gdi_client_bitmap_type)
- [`GDI_CLIENT_BRUSH_TYPE`](#gdi_client_brush_type)
- [`GDI_CLIENT_CLIENTOBJ_TYPE`](#gdi_client_clientobj_type)
- [`GDI_CLIENT_DC_TYPE`](#gdi_client_dc_type)
- [`GDI_CLIENT_DIBSECTION_TYPE`](#gdi_client_dibsection_type)
- [`GDI_CLIENT_EXTPEN_TYPE`](#gdi_client_extpen_type)
- [`GDI_CLIENT_FONT_TYPE`](#gdi_client_font_type)
- [`GDI_CLIENT_METADC16_TYPE`](#gdi_client_metadc16_type)
- [`GDI_CLIENT_METAFILE16_TYPE`](#gdi_client_metafile16_type)
- [`GDI_CLIENT_METAFILE_TYPE`](#gdi_client_metafile_type)
- [`GDI_CLIENT_PALETTE_TYPE`](#gdi_client_palette_type)
- [`GDI_CLIENT_PEN_TYPE`](#gdi_client_pen_type)
- [`GDI_CLIENT_REGION_TYPE`](#gdi_client_region_type)
- [`GDI_DBRUSH_TYPE`](#gdi_dbrush_type)
- [`GDI_DCIOBJ_TYPE`](#gdi_dciobj_type)
- [`GDI_DC_TYPE`](#gdi_dc_type)
- [`GDI_DD_DIRECTDRAW_TYPE`](#gdi_dd_directdraw_type)
- [`GDI_DD_SURFACE_TYPE`](#gdi_dd_surface_type)
- [`GDI_DEF_TYPE`](#gdi_def_type)
- [`GDI_DRVOBJ_TYPE`](#gdi_drvobj_type)
- [`GDI_EFSTATE_TYPE`](#gdi_efstate_type)
- [`GDI_HANDLE_ALTTYPE_BITS`](#gdi_handle_alttype_bits)
- [`GDI_HANDLE_ALTTYPE_MASK`](#gdi_handle_alttype_mask)
- [`GDI_HANDLE_ALTTYPE_SHIFT`](#gdi_handle_alttype_shift)
- [`GDI_HANDLE_INDEX_BITS`](#gdi_handle_index_bits)
- [`GDI_HANDLE_INDEX_MASK`](#gdi_handle_index_mask)
- [`GDI_HANDLE_INDEX_SHIFT`](#gdi_handle_index_shift)
- [`GDI_HANDLE_STOCK_BITS`](#gdi_handle_stock_bits)
- [`GDI_HANDLE_STOCK_MASK`](#gdi_handle_stock_mask)
- [`GDI_HANDLE_STOCK_SHIFT`](#gdi_handle_stock_shift)
- [`GDI_HANDLE_TYPE_BITS`](#gdi_handle_type_bits)
- [`GDI_HANDLE_TYPE_MASK`](#gdi_handle_type_mask)
- [`GDI_HANDLE_TYPE_SHIFT`](#gdi_handle_type_shift)
- [`GDI_HANDLE_UNIQUE_BITS`](#gdi_handle_unique_bits)
- [`GDI_HANDLE_UNIQUE_MASK`](#gdi_handle_unique_mask)
- [`GDI_HANDLE_UNIQUE_SHIFT`](#gdi_handle_unique_shift)
- [`GDI_ICMCXF_TYPE`](#gdi_icmcxf_type)
- [`GDI_ICMDLL_TYPE`](#gdi_icmdll_type)
- [`GDI_ICMLCS_TYPE`](#gdi_icmlcs_type)
- [`GDI_LFONT_TYPE`](#gdi_lfont_type)
- [`GDI_MAX_HANDLE_COUNT`](#gdi_max_handle_count)
- [`GDI_META_TYPE`](#gdi_meta_type)
- [`GDI_PAL_TYPE`](#gdi_pal_type)
- [`GDI_PATH_TYPE`](#gdi_path_type)
- [`GDI_PFE_TYPE`](#gdi_pfe_type)
- [`GDI_PFF_TYPE`](#gdi_pff_type)
- [`GDI_PFT_TYPE`](#gdi_pft_type)
- [`GDI_RC_TYPE`](#gdi_rc_type)
- [`GDI_RFONT_TYPE`](#gdi_rfont_type)
- [`GDI_RGN_TYPE`](#gdi_rgn_type)
- [`GDI_SPACE_TYPE`](#gdi_space_type)
- [`GDI_SPOOL_TYPE`](#gdi_spool_type)
- [`GDI_SURF_TYPE`](#gdi_surf_type)
- [`GDI_TEMP_TYPE`](#gdi_temp_type)
- [`GDI_TTFD_TYPE`](#gdi_ttfd_type)
- [`GDI_VTFD_TYPE`](#gdi_vtfd_type)

**Type Aliases**

- [`PGDI_HANDLE_ENTRY`](#pgdi_handle_entry)
- [`PGDI_SHARED_MEMORY`](#pgdi_shared_memory)

---

## ntapi::ntgdi::GDI_ALTTYPE_1

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_ALTTYPE_2

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_ALTTYPE_3

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_BMFD_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_BRUSH_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CACHE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENTOBJ_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_ALTDC_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_BITMAP_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_BRUSH_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_CLIENTOBJ_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_DC_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_DIBSECTION_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_EXTPEN_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_FONT_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_METADC16_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_METAFILE16_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_METAFILE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_PALETTE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_PEN_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_REGION_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_CLIENT_TYPE_FROM_HANDLE

*Function*

```rust
fn GDI_CLIENT_TYPE_FROM_HANDLE(Handle: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_CLIENT_TYPE_FROM_UNIQUE

*Function*

```rust
fn GDI_CLIENT_TYPE_FROM_UNIQUE(Unique: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_DBRUSH_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_DCIOBJ_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_DC_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_DD_DIRECTDRAW_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_DD_SURFACE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_DEF_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_DRVOBJ_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_EFSTATE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_ALTTYPE

*Function*

```rust
fn GDI_HANDLE_ALTTYPE(Handle: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_HANDLE_ALTTYPE_BITS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_ALTTYPE_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_ALTTYPE_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_ENTRY

*Struct*

**Fields:**
- `u: GDI_HANDLE_ENTRY_u`
- `Owner: GDI_HANDLE_ENTRY_Owner`
- `Unique: winapi::shared::ntdef::USHORT`
- `Type: winapi::shared::ntdef::UCHAR`
- `Flags: winapi::shared::ntdef::UCHAR`
- `UserPointer: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_HANDLE_ENTRY`



## ntapi::ntgdi::GDI_HANDLE_ENTRY_Owner

*Union*

**Fields:**
- `s: GDI_HANDLE_ENTRY_Owner_s`
- `Value: winapi::shared::ntdef::ULONG`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_HANDLE_ENTRY_Owner`



## ntapi::ntgdi::GDI_HANDLE_ENTRY_Owner_s

*Struct*

**Fields:**
- `ProcessId: winapi::shared::ntdef::USHORT`
- `Bitfields: winapi::shared::ntdef::USHORT`

**Methods:**

- `fn Lock(self: &Self) -> USHORT`
- `fn set_Lock(self: & mut Self, val: USHORT)`
- `fn Count(self: &Self) -> USHORT`
- `fn set_Count(self: & mut Self, val: USHORT)`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_HANDLE_ENTRY_Owner_s`



## ntapi::ntgdi::GDI_HANDLE_ENTRY_u

*Union*

**Fields:**
- `Object: winapi::shared::ntdef::PVOID`
- `NextFree: winapi::shared::ntdef::PVOID`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_HANDLE_ENTRY_u`



## ntapi::ntgdi::GDI_HANDLE_INDEX

*Function*

```rust
fn GDI_HANDLE_INDEX(Handle: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_HANDLE_INDEX_BITS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_INDEX_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_INDEX_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_STOCK

*Function*

```rust
fn GDI_HANDLE_STOCK(Handle: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_HANDLE_STOCK_BITS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_STOCK_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_STOCK_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_TYPE

*Function*

```rust
fn GDI_HANDLE_TYPE(Handle: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_HANDLE_TYPE_BITS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_TYPE_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_TYPE_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_UNIQUE_BITS

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_UNIQUE_MASK

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_HANDLE_UNIQUE_SHIFT

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_ICMCXF_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_ICMDLL_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_ICMLCS_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_LFONT_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_MAKE_HANDLE

*Function*

```rust
fn GDI_MAKE_HANDLE(Index: winapi::shared::ntdef::ULONG, Unique: winapi::shared::ntdef::ULONG) -> winapi::shared::ntdef::ULONG
```



## ntapi::ntgdi::GDI_MAX_HANDLE_COUNT

*Constant*: `usize`



## ntapi::ntgdi::GDI_META_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_PAL_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_PATH_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_PFE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_PFF_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_PFT_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_RC_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_RFONT_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_RGN_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_SHARED_MEMORY

*Struct*

**Fields:**
- `Handles: [GDI_HANDLE_ENTRY; 16384]`

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> GDI_SHARED_MEMORY`



## ntapi::ntgdi::GDI_SPACE_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_SPOOL_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_SURF_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_TEMP_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_TTFD_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::GDI_VTFD_TYPE

*Constant*: `winapi::shared::ntdef::ULONG`



## ntapi::ntgdi::PGDI_HANDLE_ENTRY

*Type Alias*: `*mut GDI_HANDLE_ENTRY`



## ntapi::ntgdi::PGDI_SHARED_MEMORY

*Type Alias*: `*mut GDI_SHARED_MEMORY`



