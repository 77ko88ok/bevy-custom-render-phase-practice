**bevy_text > text_edit**

# Module: text_edit

## Contents

**Structs**

- [`PreeditCursor`](#preeditcursor) - A selection within IME preedit text, expressed as byte offsets from the start of the preedit.

**Enums**

- [`TextEdit`](#textedit) - Deferred text input edit and navigation actions applied by the `apply_text_edits` system.

**Functions**

- [`cursor_reveal_rect`](#cursor_reveal_rect) - Returns the caret rectangle extended by one `0` advance.

---

## bevy_text::text_edit::PreeditCursor

*Struct*

A selection within IME preedit text, expressed as byte offsets from the start of the preedit.

The anchor and focus map directly onto parley's `Selection::new(anchor, focus)` when
the preedit is applied. If `anchor == focus`, the selection is a caret.

This corresponds to [`ImePredit::Commit.cursor`](https://docs.rs/bevy/latest/bevy/prelude/enum.Ime.html#variant.Preedit.field.cursor)
from `bevy_window`.

**Fields:**
- `anchor: usize` - Anchor byte offset within the preedit text.
- `focus: usize` - Focus (caret) byte offset within the preedit text.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`
- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Struct**
  - `fn field(self: &Self, name: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, name: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, index: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, index: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn name_at(self: &Self, index: usize) -> ::core::option::Option<&str>`
  - `fn index_of_name(self: &Self, name: &str) -> ::core::option::Option<usize>`
  - `fn field_len(self: &Self) -> usize`
  - `fn iter_fields(self: &Self) -> bevy_reflect::structs::FieldIter`
  - `fn to_dynamic_struct(self: &Self) -> ::core::result::Result<bevy_reflect::structs::DynamicStruct, bevy_reflect::ReflectCloneError>`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **FromReflect**
  - `fn from_reflect(reflect: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## bevy_text::text_edit::TextEdit

*Enum*

Deferred text input edit and navigation actions applied by the `apply_text_edits` system.

**Variants:**
- `Copy` - Copy the current selection into the clipboard.
- `Cut` - Copy the current selection into the clipboard, and the delete the selected text.
- `Paste` - Paste the current clipboard contents at the cursor. If there is a selection, replaces the selection with the clipboard contents instead.
- `Insert(smol_str::SmolStr)` - Insert a character or string at the cursor. If there is a selection, replaces the selection with the character instead.
- `Backspace` - Delete the character behind the cursor.
- `BackspaceWord` - Delete the word behind the cursor.
- `Delete` - Delete the character at the cursor.
- `DeleteWord` - Delete the word at the cursor.
- `Left(bool)` - Moves the cursor by one position to the left.
- `Right(bool)` - Moves the cursor by one position to the right.
- `WordLeft(bool)` - Moves the cursor a word to the left.
- `WordRight(bool)` - Moves the cursor a word to the right.
- `Up(bool)` - Moves the cursor up by one visual line.
- `Down(bool)` - Moves the cursor down by one visual line.
- `TextStart(bool)` - Moves the cursor to the start of the text.
- `TextEnd(bool)` - Moves the cursor to the end of the text.
- `HardLineStart(bool)` - Moves the cursor to the start of the current hard line.
- `HardLineEnd(bool)` - Moves the cursor to the end of the current hard line.
- `LineStart(bool)` - Moves the cursor to the start of the current visual line.
- `LineEnd(bool)` - Moves the cursor to the end of the current visual line.
- `CollapseSelection` - Collapses the current selection to a caret.
- `SelectAll` - Selects all text.
- `SelectAllIfCollapsed` - Selects all text if the current selection is collapsed.
- `MoveToPoint(bevy_math::Vec2)` - Moves the cursor to the given point.
- `SelectWordAtPoint(bevy_math::Vec2)` - Selects the word at the given point.
- `SelectLineAtPoint(bevy_math::Vec2)` - Selects the line at the given point.
- `SelectedHardLineAtPoint(bevy_math::Vec2)` - Selects the hard line at the given point.
- `ExtendSelectionToPoint(bevy_math::Vec2)` - Extends the current selection to the given point.
- `ShiftClickExtension(bevy_math::Vec2)` - Extends the current selection from the existing anchor to the given point.
- `ImeSetCompose{ value: smol_str::SmolStr, cursor: Option<PreeditCursor> }` - Set the IME preedit/composing text at the cursor, or clear it if `value` is empty.
- `ImeCommit{ value: smol_str::SmolStr }` - Accept IME composition and insert `value` at the cursor.
- `ScrollByLines(f32)` - Scroll vertically by the given number of visual lines, increasing downwards.
- `ScrollTo(bevy_math::Vec2)` - Scroll the minimum amount such that the given point is in view.
- `ScrollBy(bevy_math::Vec2)` - Scroll by the given displacement

**Methods:**

- `fn clear_ime_compose() -> Self` - Convenience constructor for a [`TextEdit::ImeSetCompose`] that clears the preedit.
- `fn is_destructive(self: &Self) -> bool` - Returns whether this actually affects the text, or is just cursor movement
- `fn apply<'a, impl Fn(char) -> bool>(self: Self, driver: &'a  mut PlainEditorDriver<TextBrush>, viewport: & mut TextViewport, cursor_margin: Vec2, clipboard: & mut bevy_clipboard::Clipboard, max_characters: Option<usize>, char_filter: impl Trait)` - Apply the [`TextEdit`] to the text editor driver and viewport.

**Trait Implementations:**

- **TypePath**
  - `fn type_path() -> &'static str`
  - `fn short_type_path() -> &'static str`
  - `fn type_ident() -> ::core::option::Option<&'static str>`
  - `fn crate_name() -> ::core::option::Option<&'static str>`
  - `fn module_path() -> ::core::option::Option<&'static str>`
- **PartialReflect**
  - `fn get_represented_type_info(self: &Self) -> ::core::option::Option<&'static bevy_reflect::TypeInfo>`
  - `fn try_apply(self: & mut Self, __value_param: &dyn bevy_reflect::PartialReflect) -> ::core::result::Result<(), bevy_reflect::ApplyError>`
  - `fn reflect_kind(self: &Self) -> bevy_reflect::ReflectKind`
  - `fn reflect_ref(self: &Self) -> bevy_reflect::ReflectRef`
  - `fn reflect_mut(self: & mut Self) -> bevy_reflect::ReflectMut`
  - `fn reflect_owned(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::ReflectOwned`
  - `fn try_into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>>`
  - `fn try_as_reflect(self: &Self) -> ::core::option::Option<&dyn bevy_reflect::Reflect>`
  - `fn try_as_reflect_mut(self: & mut Self) -> ::core::option::Option<& mut dyn bevy_reflect::Reflect>`
  - `fn into_partial_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::PartialReflect>`
  - `fn as_partial_reflect(self: &Self) -> &dyn bevy_reflect::PartialReflect`
  - `fn as_partial_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::PartialReflect`
  - `fn reflect_hash(self: &Self) -> ::core::option::Option<u64>`
  - `fn reflect_partial_eq(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<bool>`
  - `fn reflect_partial_cmp(self: &Self, value: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<::core::cmp::Ordering>`
  - `fn reflect_clone(self: &Self) -> ::core::result::Result<bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>, bevy_reflect::ReflectCloneError>`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Enum**
  - `fn field(self: &Self, __name_param: &str) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_at(self: &Self, __index_param: usize) -> ::core::option::Option<&dyn bevy_reflect::PartialReflect>`
  - `fn field_mut(self: & mut Self, __name_param: &str) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn field_at_mut(self: & mut Self, __index_param: usize) -> ::core::option::Option<& mut dyn bevy_reflect::PartialReflect>`
  - `fn index_of(self: &Self, __name_param: &str) -> ::core::option::Option<usize>`
  - `fn name_at(self: &Self, __index_param: usize) -> ::core::option::Option<&str>`
  - `fn iter_fields(self: &Self) -> bevy_reflect::enums::VariantFieldIter`
  - `fn field_len(self: &Self) -> usize`
  - `fn variant_name(self: &Self) -> &str`
  - `fn variant_index(self: &Self) -> usize`
  - `fn variant_type(self: &Self) -> bevy_reflect::enums::VariantType`
  - `fn to_dynamic_enum(self: &Self) -> ::core::result::Result<bevy_reflect::enums::DynamicEnum, bevy_reflect::ReflectCloneError>`
- **FromReflect**
  - `fn from_reflect(__param0: &dyn bevy_reflect::PartialReflect) -> ::core::option::Option<Self>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Reflect**
  - `fn into_any(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn ::core::any::Any>`
  - `fn as_any(self: &Self) -> &dyn ::core::any::Any`
  - `fn as_any_mut(self: & mut Self) -> & mut dyn ::core::any::Any`
  - `fn into_reflect(self: bevy_reflect::__macro_exports::alloc_utils::Box<Self>) -> bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>`
  - `fn as_reflect(self: &Self) -> &dyn bevy_reflect::Reflect`
  - `fn as_reflect_mut(self: & mut Self) -> & mut dyn bevy_reflect::Reflect`
  - `fn set(self: & mut Self, value: bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>) -> ::core::result::Result<(), bevy_reflect::__macro_exports::alloc_utils::Box<dyn bevy_reflect::Reflect>>`
- **GetTypeRegistration**
  - `fn get_type_registration() -> bevy_reflect::TypeRegistration`
  - `fn register_type_dependencies(registry: & mut bevy_reflect::TypeRegistry)`
- **Typed**
  - `fn type_info() -> &'static bevy_reflect::TypeInfo`



## bevy_text::text_edit::cursor_reveal_rect

*Function*

Returns the caret rectangle extended by one `0` advance.

```rust
fn cursor_reveal_rect(driver: & mut parley::PlainEditorDriver<crate::TextBrush>) -> Option<bevy_math::Rect>
```



