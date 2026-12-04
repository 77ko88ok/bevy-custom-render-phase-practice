**bevy_text > editing**

# Module: editing

## Contents

**Structs**

- [`EditableText`](#editabletext) - A plain-text text input field.
- [`EditableTextFilter`](#editabletextfilter) - Sets a per-character filter for this text input. Insert and paste edits are ignored if the filter rejects any character.
- [`EditableTextGeneration`](#editabletextgeneration) - Wrapper around a `parley::Generation`. Used to track when `TextLayoutInfo` is stale and needs reupdating.
- [`TextEditChange`](#texteditchange) - Triggered after applying all pending [`TextEdit`]s to the [`EditableText`] by [`apply_text_edits`].

**Enums**

- [`TextReadWriteMode`](#textreadwritemode) - Indicates whether the text is editable, or is in "readonly" mode. A special "static" mode is

**Functions**

- [`apply_text_edits`](#apply_text_edits) - Applies pending text edit actions to all [`EditableText`] widgets.

---

## bevy_text::editing::EditableText

*Struct*

A plain-text text input field.

Please see this module docs for more details on usage and functionality.

Note that text editing operations are trickier than they might first appear,
due to the complexities of Unicode text handling.

As a result, we store an internal [`PlainEditor`] instance,
which manages both the text content and the cursor position,
and provides methods for applying text edits and cursor movements correctly
according to Unicode rules.

**Fields:**
- `editor: parley::PlainEditor<crate::TextBrush>` - A [`parley::PlainEditor`], tracking both the text content and cursor position.
- `viewport: crate::scroll::TextViewport` - The bounds of the visible portion of the text layout.
- `pending_edits: Vec<crate::TextEdit>` - Text edit actions that have been requested but not yet applied.
- `pending_paste: Option<bevy_clipboard::ClipboardRead>` - A paste operation that is awaiting clipboard I/O.
- `cursor_margin: bevy_math::Vec2` - Cursor reveal margins as fractions of the viewport size.
- `cursor_width: f32` - Cursor width, relative to font size
- `cursor_blink_period: core::time::Duration` - Cursor blink period in seconds.
- `max_characters: Option<usize>` - Maximum number of characters the text input can contain.
- `visible_lines: Option<f32>` - Sets the input’s height in number of visible lines.
- `visible_width: Option<f32>` - Sets the input's width in number of visible glyphs.
- `allow_newlines: bool` - Allow new lines

**Methods:**

- `fn new<impl AsRef<str>>(initial_text: impl Trait) -> Self` - Creates a new `EditableText` with its buffer already containing some initial text and
- `fn editor(self: &Self) -> &PlainEditor<TextBrush>` - Access the internal [`PlainEditor`].
- `fn editor_mut(self: & mut Self) -> & mut PlainEditor<TextBrush>` - Mutably access the internal [`PlainEditor`].
- `fn value(self: &Self) -> SplitString` - Get the current text input as a [`SplitString`].
- `fn queue_edit(self: & mut Self, edit: TextEdit)` - Queue a [`TextEdit`] action to be applied later by the [`apply_text_edits`] system.
- `fn apply_pending_edits<impl Fn(char) -> bool>(self: & mut Self, font_context: & mut FontContext, layout_context: & mut LayoutContext<TextBrush>, clipboard: & mut bevy_clipboard::Clipboard, char_filter: impl Trait)` - Applies all [`TextEdit`]s in `pending_edits` immediately, updating the [`PlainEditor`] text / cursor state accordingly.
- `fn clear(self: & mut Self)` - Clears the input's text buffer and any pending edits, and moves the cursor to the start.
- `fn is_composing(self: &Self) -> bool` - Is the IME currently composing text for this input?

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_text::editing::EditableTextFilter

*Struct*

Sets a per-character filter for this text input. Insert and paste edits are ignored if the filter rejects any character.

The filter does not apply to characters already within the `EditableText`'s text buffer.

**Tuple Struct**: `()`

**Methods:**

- `fn new<impl Fn(char) -> bool + Send + Sync + 'static>(filter: impl Trait) -> Self` - Create a new `EditableTextFilter` from the given filter function.

**Trait Implementations:**

- **Default**
  - `fn default() -> Self`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_text::editing::EditableTextGeneration

*Struct*

Wrapper around a `parley::Generation`. Used to track when `TextLayoutInfo` is stale and needs reupdating.
The initial `Generation` of the `PlainEditor` is not equal to the default `Generation` value, so the
`TextLayoutInfo` will always be given an initial update.

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Deref**
  - `fn deref(self: &Self) -> &<Self as >::Target`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Default**
  - `fn default() -> Self`
- **DerefMut**
  - `fn deref_mut(self: & mut Self) -> & mut <Self as >::Target`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## bevy_text::editing::TextEditChange

*Struct*

Triggered after applying all pending [`TextEdit`]s to the [`EditableText`] by [`apply_text_edits`].

As [`TextEdit`] includes cursor motions, this will be emitted even if [`EditableText::value`] is unchanged.

**Traits:** Event

**Trait Implementations:**

- **EntityEvent**
  - `fn event_target(self: &Self) -> bevy_ecs::entity::Entity`



## bevy_text::editing::TextReadWriteMode

*Enum*

Indicates whether the text is editable, or is in "readonly" mode. A special "static" mode is
also available, which is used by the feathers number input widget.

**Variants:**
- `Editable` - Text input functions normally
- `ReadOnly` - Cursor movement, selection, and copy to clipboard is still enabled, but no mutations are allowed
- `Static` - Display only, all interactions disabled - this is used by number input widget when dragging.

**Traits:** Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn map_entities<M>(this: & mut Self, mapper: & mut M)`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`



## bevy_text::editing::apply_text_edits

*Function*

Applies pending text edit actions to all [`EditableText`] widgets.

```rust
fn apply_text_edits(query: Query<(Entity, & mut EditableText, Option<&EditableTextFilter>, &EditableTextGeneration)>, font_context: ResMut<crate::FontCx>, layout_context: ResMut<crate::LayoutCx>, clipboard: ResMut<bevy_clipboard::Clipboard>, commands: Commands)
```



