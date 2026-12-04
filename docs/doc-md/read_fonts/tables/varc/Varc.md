**read_fonts > tables > varc > Varc**

# Module: tables::varc::Varc

## Contents

**Functions**

- [`axis_indices_list_offset`](#axis_indices_list_offset)
- [`condition_list_offset`](#condition_list_offset)
- [`coverage`](#coverage) - Attempt to resolve [`coverage_offset`][Self::coverage_offset].
- [`coverage_offset`](#coverage_offset)
- [`multi_var_store_offset`](#multi_var_store_offset)
- [`var_composite_glyphs_offset`](#var_composite_glyphs_offset)

---

## read_fonts::tables::varc::Varc::axis_indices_list_offset

*Function*

```rust
fn axis_indices_list_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::varc::Varc::condition_list_offset

*Function*

```rust
fn condition_list_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::varc::Varc::coverage

*Function*

Attempt to resolve [`coverage_offset`][Self::coverage_offset].

```rust
fn coverage(self: &Self) -> Result<CoverageTable<'a>, ReadError>
```



## read_fonts::tables::varc::Varc::coverage_offset

*Function*

```rust
fn coverage_offset(self: &Self) -> Offset32
```



## read_fonts::tables::varc::Varc::multi_var_store_offset

*Function*

```rust
fn multi_var_store_offset(self: &Self) -> Nullable<Offset32>
```



## read_fonts::tables::varc::Varc::var_composite_glyphs_offset

*Function*

```rust
fn var_composite_glyphs_offset(self: &Self) -> Offset32
```



