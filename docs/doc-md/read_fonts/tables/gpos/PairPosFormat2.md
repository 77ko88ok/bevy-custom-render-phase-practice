**read_fonts > tables > gpos > PairPosFormat2**

# Module: tables::gpos::PairPosFormat2

## Contents

**Functions**

- [`class_def1`](#class_def1) - Attempt to resolve [`class_def1_offset`][Self::class_def1_offset].
- [`class_def1_offset`](#class_def1_offset) - Offset to ClassDef table, from beginning of PairPos subtable
- [`class_def2`](#class_def2) - Attempt to resolve [`class_def2_offset`][Self::class_def2_offset].
- [`class_def2_offset`](#class_def2_offset) - Offset to ClassDef table, from beginning of PairPos subtable
- [`coverage_offset`](#coverage_offset) - Offset to Coverage table, from beginning of PairPos subtable.

---

## read_fonts::tables::gpos::PairPosFormat2::class_def1

*Function*

Attempt to resolve [`class_def1_offset`][Self::class_def1_offset].

```rust
fn class_def1(self: &Self) -> Result<ClassDef<'a>, ReadError>
```



## read_fonts::tables::gpos::PairPosFormat2::class_def1_offset

*Function*

Offset to ClassDef table, from beginning of PairPos subtable
— for the first glyph of the pair.

```rust
fn class_def1_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gpos::PairPosFormat2::class_def2

*Function*

Attempt to resolve [`class_def2_offset`][Self::class_def2_offset].

```rust
fn class_def2(self: &Self) -> Result<ClassDef<'a>, ReadError>
```



## read_fonts::tables::gpos::PairPosFormat2::class_def2_offset

*Function*

Offset to ClassDef table, from beginning of PairPos subtable
— for the second glyph of the pair.

```rust
fn class_def2_offset(self: &Self) -> Offset16
```



## read_fonts::tables::gpos::PairPosFormat2::coverage_offset

*Function*

Offset to Coverage table, from beginning of PairPos subtable.

```rust
fn coverage_offset(self: &Self) -> Offset16
```



