**bevy_text > text_access**

# Module: text_access

## Contents

**Structs**

- [`TextIterScratch`](#textiterscratch) - Scratch buffer used to store intermediate state when iterating over text spans.
- [`TextReader`](#textreader) - System parameter for reading text spans in a text block.
- [`TextSpanIter`](#textspaniter) - Iterator returned by [`TextReader::iter`].
- [`TextWriter`](#textwriter) - System parameter for reading and writing text spans in a text block.

**Traits**

- [`TextSection`](#textsection) - Helper trait for using the [`TextReader`] and [`TextWriter`] system params.

---

## bevy_text::text_access::TextIterScratch

*Struct*

Scratch buffer used to store intermediate state when iterating over text spans.

**Traits:** Resource

**Trait Implementations:**

- **Component**
  - `fn register_required_components(_requiree: bevy_ecs::component::ComponentId, required_components: & mut bevy_ecs::component::RequiredComponentsRegistrator)`
  - `fn clone_behavior() -> bevy_ecs::component::ComponentCloneBehavior`
  - `fn relationship_accessor() -> ::core::option::Option<bevy_ecs::relationship::ComponentRelationshipAccessor<Self>>`
- **Default**
  - `fn default() -> Self`



## bevy_text::text_access::TextReader

*Struct*

System parameter for reading text spans in a text block.

`R` is the root text component.

**Generic Parameters:**
- 'w
- 's
- R

**Methods:**

- `fn iter(self: & mut Self, root_entity: Entity) -> TextSpanIter<R>` - Returns an iterator over text spans in a text block, starting with the root entity.
- `fn get(self: & mut Self, root_entity: Entity, index: usize) -> Option<(Entity, usize, TextElement)>` - Gets a text span or inline box within a text block at a specific index in the flattened span list.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



## bevy_text::text_access::TextSection

*Trait*

Helper trait for using the [`TextReader`] and [`TextWriter`] system params.

**Methods:**

- `get_text`: Returns the text for this section.
- `get_text_mut`: Returns a mutable reference to the text for this section.



## bevy_text::text_access::TextSpanIter

*Struct*

Iterator returned by [`TextReader::iter`].

Iterates all spans in a text block according to hierarchy traversal order.
Does *not* flatten interspersed ghost nodes. Only contiguous spans are traversed.

**Generic Parameters:**
- 'a
- R

**Trait Implementations:**

- **Iterator**
  - `fn next(self: & mut Self) -> Option<<Self as >::Item>`
- **Drop**
  - `fn drop(self: & mut Self)`



## bevy_text::text_access::TextWriter

*Struct*

System parameter for reading and writing text spans in a text block.

`R` is the root text component, and `S` is the text span component on children.

**Generic Parameters:**
- 'w
- 's
- R

**Methods:**

- `fn get(self: & mut Self, root_entity: Entity, index: usize) -> Option<(Entity, usize, Mut<String>, Mut<TextFont>, Mut<TextColor>, Mut<LineHeight>, Mut<LetterSpacing>)>` - Gets a mutable reference to a text span within a text block at a specific index in the flattened span list.
- `fn get_text(self: & mut Self, root_entity: Entity, index: usize) -> Option<Mut<String>>` - Gets the text value of a text span within a text block at a specific index in the flattened span list.
- `fn get_font(self: & mut Self, root_entity: Entity, index: usize) -> Option<Mut<TextFont>>` - Gets the [`TextFont`] of a text span within a text block at a specific index in the flattened span list.
- `fn get_color(self: & mut Self, root_entity: Entity, index: usize) -> Option<Mut<TextColor>>` - Gets the [`TextColor`] of a text span within a text block at a specific index in the flattened span list.
- `fn get_line_height(self: & mut Self, root_entity: Entity, index: usize) -> Option<Mut<LineHeight>>` - Gets the [`LineHeight`] of a text span within a text block at a specific index in the flattened span list.
- `fn get_letter_spacing(self: & mut Self, root_entity: Entity, index: usize) -> Option<Mut<LetterSpacing>>` - Gets the [`LetterSpacing`] of a text span within a text block at a specific index in the flattened span list.
- `fn text(self: & mut Self, root_entity: Entity, index: usize) -> Mut<String>` - Gets the text value of a text span within a text block at a specific index in the flattened span list.
- `fn font(self: & mut Self, root_entity: Entity, index: usize) -> Mut<TextFont>` - Gets the [`TextFont`] of a text span within a text block at a specific index in the flattened span list.
- `fn color(self: & mut Self, root_entity: Entity, index: usize) -> Mut<TextColor>` - Gets the [`TextColor`] of a text span within a text block at a specific index in the flattened span list.
- `fn line_height(self: & mut Self, root_entity: Entity, index: usize) -> Mut<LineHeight>` - Gets the [`LineHeight`] of a text span within a text block at a specific index in the flattened span list.
- `fn letter_spacing(self: & mut Self, root_entity: Entity, index: usize) -> Mut<LetterSpacing>` - Gets the [`LetterSpacing`] of a text span within a text block at a specific index in the flattened span list.
- `fn for_each<impl FnMut(Entity, usize, Mut<String>, Mut<TextFont>, Mut<TextColor>, Mut<LineHeight>, Mut<LetterSpacing>)>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span in a text block, starting with the root entity.
- `fn for_each_text<impl FnMut(Mut<String>)>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span's string value in a text block, starting with the root entity.
- `fn for_each_font<impl FnMut(Mut<TextFont>)>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span's [`TextFont`] in a text block, starting with the root entity.
- `fn for_each_color<impl FnMut(Mut<TextColor>)>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span's [`TextColor`] in a text block, starting with the root entity.
- `fn for_each_line_height<impl FnMut(Mut<LineHeight>)>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span's [`LineHeight`] in a text block, starting with the root entity.
- `fn for_each_letter_spacing<impl FnMut(Mut<LetterSpacing>)>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span's [`LetterSpacing`] in a text block, starting with the root entity.
- `fn for_each_until<impl FnMut(Entity, usize, Mut<String>, Mut<TextFont>, Mut<TextColor>, Mut<LineHeight>, Mut<LetterSpacing>) -> bool>(self: & mut Self, root_entity: Entity, callback: impl Trait)` - Invokes a callback on each span in a text block, starting with the root entity.

**Traits:** ReadOnlySystemParam

**Trait Implementations:**

- **SystemParam**
  - `fn init_state(world: & mut bevy_ecs::world::World) -> <Self as >::State`
  - `fn init_access(state: &<Self as >::State, system_meta: & mut bevy_ecs::system::SystemMeta, system_access: & mut bevy_ecs::system::SystemAccess, world: & mut bevy_ecs::world::World)`
  - `fn apply(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: & mut bevy_ecs::world::World)`
  - `fn queue(state: & mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::DeferredWorld)`
  - `fn get_param<'w, 's>(state: &'s  mut <Self as >::State, system_meta: &bevy_ecs::system::SystemMeta, world: bevy_ecs::world::unsafe_world_cell::UnsafeWorldCell<'w>, change_tick: bevy_ecs::change_detection::Tick) -> ::core::result::Result<<Self as >::Item, bevy_ecs::system::SystemParamValidationError>`



