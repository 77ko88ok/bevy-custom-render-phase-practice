**accesskit**

# Module: accesskit

## Contents

**Structs**

- [`ActionRequest`](#actionrequest)
- [`Color`](#color) - A color represented in 8-bit sRGB plus alpha.
- [`CustomAction`](#customaction) - Defines a custom action for a UI element.
- [`Node`](#node) - A single accessible object. A complete UI is represented as a tree of these.
- [`NodeId`](#nodeid) - The stable identity of a [`Node`], unique within the node's tree.
- [`TextDecoration`](#textdecoration) - The style and color for a type of text decoration.
- [`TextPosition`](#textposition)
- [`TextSelection`](#textselection)
- [`Tree`](#tree) - The data associated with an accessibility tree that's global to the
- [`TreeId`](#treeid) - The stable identity of a [`Tree`].
- [`TreeUpdate`](#treeupdate) - A serializable representation of an atomic change to a [`Tree`].

**Enums**

- [`Action`](#action) - An action to be taken on an accessibility node.
- [`ActionData`](#actiondata)
- [`AriaCurrent`](#ariacurrent)
- [`AutoComplete`](#autocomplete)
- [`HasPopup`](#haspopup)
- [`Invalid`](#invalid) - Indicates if a form control has invalid input or if a web DOM element has an
- [`ListStyle`](#liststyle)
- [`Live`](#live)
- [`Orientation`](#orientation)
- [`Role`](#role) - The type of an accessibility node.
- [`ScrollHint`](#scrollhint) - A suggestion about where the node being scrolled into view should be
- [`ScrollUnit`](#scrollunit) - The amount by which to scroll in the direction specified by one of the
- [`SortDirection`](#sortdirection)
- [`TextAlign`](#textalign)
- [`TextDecorationStyle`](#textdecorationstyle)
- [`TextDirection`](#textdirection)
- [`Toggled`](#toggled)
- [`VerticalOffset`](#verticaloffset)

**Traits**

- [`ActionHandler`](#actionhandler) - Handles requests from assistive technologies or other clients.
- [`ActivationHandler`](#activationhandler) - Handles activation of the application's accessibility implementation.
- [`DeactivationHandler`](#deactivationhandler) - Handles deactivation of the application's accessibility implementation.

**Type Aliases**

- [`NodeIdContent`](#nodeidcontent)

---

## accesskit::Action

*Enum*

An action to be taken on an accessibility node.

**Variants:**
- `Click` - Do the equivalent of a single click or tap.
- `Focus`
- `Blur`
- `Collapse`
- `Expand`
- `CustomAction` - Requires [`ActionRequest::data`] to be set to [`ActionData::CustomAction`].
- `Decrement` - Decrement a numeric value by one step.
- `Increment` - Increment a numeric value by one step.
- `HideTooltip`
- `ShowTooltip`
- `ReplaceSelectedText` - Delete any selected text in the control's text value and
- `ScrollDown` - Scroll down by the specified unit.
- `ScrollLeft` - Scroll left by the specified unit.
- `ScrollRight` - Scroll right by the specified unit.
- `ScrollUp` - Scroll up by the specified unit.
- `ScrollIntoView` - Scroll any scrollable containers to make the target node visible.
- `ScrollToPoint` - Scroll the given object to a specified point in the tree's container
- `SetScrollOffset` - Requires [`ActionRequest::data`] to be set to [`ActionData::SetScrollOffset`].
- `SetTextSelection` - Requires [`ActionRequest::data`] to be set to [`ActionData::SetTextSelection`].
- `SetSequentialFocusNavigationStartingPoint` - Don't focus this node, but set it as the sequential focus navigation
- `SetValue` - Replace the value of the control with the specified value and
- `ShowContextMenu`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::ActionData

*Enum*

**Variants:**
- `CustomAction(i32)`
- `Value(alloc::boxed::Box<str>)`
- `NumericValue(f64)`
- `ScrollUnit(ScrollUnit)`
- `ScrollHint(ScrollHint)` - Optional suggestion for [`Action::ScrollIntoView`], specifying
- `ScrollToPoint(Point)` - Target for [`Action::ScrollToPoint`], in platform-native coordinates
- `SetScrollOffset(Point)` - Target for [`Action::SetScrollOffset`], in the coordinate space
- `SetTextSelection(TextSelection)`

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::ActionHandler

*Trait*

Handles requests from assistive technologies or other clients.

**Methods:**

- `do_action`: Perform the requested action. If the requested action is not supported,



## accesskit::ActionRequest

*Struct*

**Fields:**
- `action: Action`
- `target_tree: TreeId`
- `target_node: NodeId`
- `data: Option<ActionData>`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::ActivationHandler

*Trait*

Handles activation of the application's accessibility implementation.

**Methods:**

- `request_initial_tree`: Requests a [`TreeUpdate`] with a full tree. If the application



## accesskit::AriaCurrent

*Enum*

**Variants:**
- `False`
- `True`
- `Page`
- `Step`
- `Location`
- `Date`
- `Time`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::AutoComplete

*Enum*

**Variants:**
- `Inline`
- `List`
- `Both`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::Color

*Struct*

A color represented in 8-bit sRGB plus alpha.

**Fields:**
- `red: u8`
- `green: u8`
- `blue: u8`
- `alpha: u8`

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## accesskit::CustomAction

*Struct*

Defines a custom action for a UI element.

For example, a list UI can allow a user to reorder items in the list by dragging the
items.

**Fields:**
- `id: i32`
- `description: alloc::boxed::Box<str>`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::DeactivationHandler

*Trait*

Handles deactivation of the application's accessibility implementation.

**Methods:**

- `deactivate_accessibility`: Deactivate the application's accessibility implementation and drop any



## accesskit::HasPopup

*Enum*

**Variants:**
- `Menu`
- `Listbox`
- `Tree`
- `Grid`
- `Dialog`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::Invalid

*Enum*

Indicates if a form control has invalid input or if a web DOM element has an
[`aria-invalid`] attribute.

[`aria-invalid`]: https://www.w3.org/TR/wai-aria-1.1/#aria-invalid

**Variants:**
- `True`
- `Grammar`
- `Spelling`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::ListStyle

*Enum*

**Variants:**
- `Circle`
- `Disc`
- `Image`
- `Numeric`
- `Square`
- `Other` - Language specific ordering (alpha, roman, cjk-ideographic, etc...)

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::Live

*Enum*

**Variants:**
- `Off`
- `Polite`
- `Assertive`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::Node

*Struct*

A single accessible object. A complete UI is represented as a tree of these.

For brevity, and to make more of the documentation usable in bindings
to other languages, documentation of getter methods is written as if
documenting fields in a struct, and such methods are referred to
as properties.

**Methods:**

- `fn popup_for(self: &Self) -> Option<NodeId>`
- `fn set_popup_for(self: & mut Self, value: NodeId)`
- `fn clear_popup_for(self: & mut Self)`
- `fn scroll_y_min(self: &Self) -> Option<f64>`
- `fn set_scroll_y_min(self: & mut Self, value: f64)`
- `fn clear_scroll_y_min(self: & mut Self)`
- `fn described_by(self: &Self) -> &[NodeId]`
- `fn set_described_by<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_described_by(self: & mut Self)`
- `fn next_on_line(self: &Self) -> Option<NodeId>`
- `fn set_next_on_line(self: & mut Self, value: NodeId)`
- `fn clear_next_on_line(self: & mut Self)`
- `fn scroll_x_max(self: &Self) -> Option<f64>`
- `fn set_scroll_x_max(self: & mut Self, value: f64)`
- `fn clear_scroll_x_max(self: & mut Self)`
- `fn underline(self: &Self) -> Option<TextDecoration>`
- `fn set_underline(self: & mut Self, value: TextDecoration)`
- `fn clear_underline(self: & mut Self)`
- `fn transform(self: &Self) -> Option<&Affine>` - An affine transform to apply to any coordinates within this node
- `fn set_transform<impl Into<Box<Affine>>>(self: & mut Self, value: impl Trait)`
- `fn clear_transform(self: & mut Self)`
- `fn bounds(self: &Self) -> Option<Rect>` - The bounding box of this node, in the node's coordinate space.
- `fn set_bounds(self: & mut Self, value: Rect)`
- `fn clear_bounds(self: & mut Self)`
- `fn text_selection(self: &Self) -> Option<&TextSelection>`
- `fn set_text_selection<impl Into<Box<TextSelection>>>(self: & mut Self, value: impl Trait)`
- `fn clear_text_selection(self: & mut Self)`
- `fn tree_id(self: &Self) -> Option<TreeId>` - The tree that this node grafts. When set, this node acts as a graft
- `fn set_tree_id(self: & mut Self, value: TreeId)`
- `fn clear_tree_id(self: & mut Self)`
- `fn in_page_link_target(self: &Self) -> Option<NodeId>`
- `fn set_in_page_link_target(self: & mut Self, value: NodeId)`
- `fn clear_in_page_link_target(self: & mut Self)`
- `fn scroll_x(self: &Self) -> Option<f64>`
- `fn set_scroll_x(self: & mut Self, value: f64)`
- `fn clear_scroll_x(self: & mut Self)`
- `fn new(role: Role) -> Self`
- `fn overline(self: &Self) -> Option<TextDecoration>`
- `fn set_overline(self: & mut Self, value: TextDecoration)`
- `fn clear_overline(self: & mut Self)`
- `fn push_child(self: & mut Self, item: NodeId)`
- `fn active_descendant(self: &Self) -> Option<NodeId>` - For a composite widget such as a listbox, tree, or grid, identifies
- `fn set_active_descendant(self: & mut Self, value: NodeId)`
- `fn clear_active_descendant(self: & mut Self)`
- `fn braille_label(self: &Self) -> Option<&str>`
- `fn set_braille_label<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_braille_label(self: & mut Self)`
- `fn background_color(self: &Self) -> Option<Color>` - Background color.
- `fn set_background_color(self: & mut Self, value: Color)`
- `fn clear_background_color(self: & mut Self)`
- `fn role(self: &Self) -> Role`
- `fn set_role(self: & mut Self, value: Role)`
- `fn supports_action(self: &Self, action: Action) -> bool`
- `fn add_action(self: & mut Self, action: Action)`
- `fn remove_action(self: & mut Self, action: Action)`
- `fn clear_actions(self: & mut Self)`
- `fn child_supports_action(self: &Self, action: Action) -> bool` - Return whether the specified action is in the set supported on this node's
- `fn add_child_action(self: & mut Self, action: Action)` - Add the specified action to the set supported on this node's direct
- `fn remove_child_action(self: & mut Self, action: Action)` - Remove the specified action from the set supported on this node's direct
- `fn clear_child_actions(self: & mut Self)` - Clear the set of actions supported on this node's direct children in the
- `fn character_lengths(self: &Self) -> &[u8]` - For text runs, the length (non-inclusive) of each character
- `fn set_character_lengths<impl Into<Box<[u8]>>>(self: & mut Self, value: impl Trait)`
- `fn clear_character_lengths(self: & mut Self)`
- `fn row_index_text(self: &Self) -> Option<&str>`
- `fn set_row_index_text<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_row_index_text(self: & mut Self)`
- `fn position_in_set(self: &Self) -> Option<usize>` - For items like [`Role::ListBoxOption`], specifies their index in the item list.
- `fn set_position_in_set(self: & mut Self, value: usize)`
- `fn clear_position_in_set(self: & mut Self)`
- `fn push_labelled_by(self: & mut Self, item: NodeId)`
- `fn tooltip(self: &Self) -> Option<&str>` - If a node's only accessible name comes from a tooltip, it should be
- `fn set_tooltip<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_tooltip(self: & mut Self)`
- `fn level(self: &Self) -> Option<usize>`
- `fn set_level(self: & mut Self, value: usize)`
- `fn clear_level(self: & mut Self)`
- `fn html_tag(self: &Self) -> Option<&str>`
- `fn set_html_tag<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_html_tag(self: & mut Self)`
- `fn flow_to(self: &Self) -> &[NodeId]`
- `fn set_flow_to<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_flow_to(self: & mut Self)`
- `fn role_description(self: &Self) -> Option<&str>` - An optional string that may override an assistive technology's
- `fn set_role_description<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_role_description(self: & mut Self)`
- `fn row_span(self: &Self) -> Option<usize>`
- `fn set_row_span(self: & mut Self, value: usize)`
- `fn clear_row_span(self: & mut Self)`
- `fn invalid(self: &Self) -> Option<Invalid>`
- `fn set_invalid(self: & mut Self, value: Invalid)`
- `fn clear_invalid(self: & mut Self)`
- `fn toggled(self: &Self) -> Option<Toggled>`
- `fn set_toggled(self: & mut Self, value: Toggled)`
- `fn clear_toggled(self: & mut Self)`
- `fn live(self: &Self) -> Option<Live>`
- `fn set_live(self: & mut Self, value: Live)`
- `fn clear_live(self: & mut Self)`
- `fn text_direction(self: &Self) -> Option<TextDirection>`
- `fn set_text_direction(self: & mut Self, value: TextDirection)`
- `fn clear_text_direction(self: & mut Self)`
- `fn orientation(self: &Self) -> Option<Orientation>`
- `fn set_orientation(self: & mut Self, value: Orientation)`
- `fn clear_orientation(self: & mut Self)`
- `fn sort_direction(self: &Self) -> Option<SortDirection>`
- `fn set_sort_direction(self: & mut Self, value: SortDirection)`
- `fn clear_sort_direction(self: & mut Self)`
- `fn aria_current(self: &Self) -> Option<AriaCurrent>`
- `fn set_aria_current(self: & mut Self, value: AriaCurrent)`
- `fn clear_aria_current(self: & mut Self)`
- `fn auto_complete(self: &Self) -> Option<AutoComplete>`
- `fn set_auto_complete(self: & mut Self, value: AutoComplete)`
- `fn clear_auto_complete(self: & mut Self)`
- `fn has_popup(self: &Self) -> Option<HasPopup>`
- `fn set_has_popup(self: & mut Self, value: HasPopup)`
- `fn clear_has_popup(self: & mut Self)`
- `fn list_style(self: &Self) -> Option<ListStyle>` - The list style type. Only available on list items.
- `fn set_list_style(self: & mut Self, value: ListStyle)`
- `fn clear_list_style(self: & mut Self)`
- `fn text_align(self: &Self) -> Option<TextAlign>`
- `fn set_text_align(self: & mut Self, value: TextAlign)`
- `fn clear_text_align(self: & mut Self)`
- `fn vertical_offset(self: &Self) -> Option<VerticalOffset>`
- `fn set_vertical_offset(self: & mut Self, value: VerticalOffset)`
- `fn clear_vertical_offset(self: & mut Self)`
- `fn class_name(self: &Self) -> Option<&str>`
- `fn set_class_name<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_class_name(self: & mut Self)`
- `fn push_custom_action(self: & mut Self, item: CustomAction)`
- `fn language(self: &Self) -> Option<&str>` - An [IETF language tag](https://www.rfc-editor.org/info/bcp47).
- `fn set_language<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_language(self: & mut Self)`
- `fn row_index(self: &Self) -> Option<usize>`
- `fn set_row_index(self: & mut Self, value: usize)`
- `fn clear_row_index(self: & mut Self)`
- `fn access_key(self: &Self) -> Option<&str>` - A single character, usually part of this node's name, that can be pressed,
- `fn set_access_key<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_access_key(self: & mut Self)`
- `fn push_controlled(self: & mut Self, item: NodeId)`
- `fn row_count(self: &Self) -> Option<usize>`
- `fn set_row_count(self: & mut Self, value: usize)`
- `fn clear_row_count(self: & mut Self)`
- `fn description(self: &Self) -> Option<&str>`
- `fn set_description<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_description(self: & mut Self)`
- `fn children(self: &Self) -> &[NodeId]`
- `fn set_children<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_children(self: & mut Self)`
- `fn font_size(self: &Self) -> Option<f32>` - Font size is in pixels.
- `fn set_font_size(self: & mut Self, value: f32)`
- `fn clear_font_size(self: & mut Self)`
- `fn numeric_value_step(self: &Self) -> Option<f64>`
- `fn set_numeric_value_step(self: & mut Self, value: f64)`
- `fn clear_numeric_value_step(self: & mut Self)`
- `fn push_owned(self: & mut Self, item: NodeId)`
- `fn value(self: &Self) -> Option<&str>`
- `fn set_value<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_value(self: & mut Self)`
- `fn min_numeric_value(self: &Self) -> Option<f64>`
- `fn set_min_numeric_value(self: & mut Self, value: f64)`
- `fn clear_min_numeric_value(self: & mut Self)`
- `fn is_expanded(self: &Self) -> Option<bool>` - Whether this node is expanded, collapsed, or neither.
- `fn set_expanded(self: & mut Self, value: bool)`
- `fn clear_expanded(self: & mut Self)`
- `fn labelled_by(self: &Self) -> &[NodeId]`
- `fn set_labelled_by<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_labelled_by(self: & mut Self)`
- `fn scroll_y_max(self: &Self) -> Option<f64>`
- `fn set_scroll_y_max(self: & mut Self, value: f64)`
- `fn clear_scroll_y_max(self: & mut Self)`
- `fn character_positions(self: &Self) -> Option<&[f32]>` - For text runs, this is the position of each character within
- `fn set_character_positions<impl Into<Box<[f32]>>>(self: & mut Self, value: impl Trait)`
- `fn clear_character_positions(self: & mut Self)`
- `fn is_hidden(self: &Self) -> bool` - Exclude this node and its descendants from the tree presented to
- `fn set_hidden(self: & mut Self)`
- `fn clear_hidden(self: & mut Self)`
- `fn is_multiselectable(self: &Self) -> bool`
- `fn set_multiselectable(self: & mut Self)`
- `fn clear_multiselectable(self: & mut Self)`
- `fn is_required(self: &Self) -> bool`
- `fn set_required(self: & mut Self)`
- `fn clear_required(self: & mut Self)`
- `fn is_visited(self: &Self) -> bool`
- `fn set_visited(self: & mut Self)`
- `fn clear_visited(self: & mut Self)`
- `fn is_busy(self: &Self) -> bool`
- `fn set_busy(self: & mut Self)`
- `fn clear_busy(self: & mut Self)`
- `fn is_live_atomic(self: &Self) -> bool`
- `fn set_live_atomic(self: & mut Self)`
- `fn clear_live_atomic(self: & mut Self)`
- `fn is_modal(self: &Self) -> bool` - If a dialog box is marked as explicitly modal.
- `fn set_modal(self: & mut Self)`
- `fn clear_modal(self: & mut Self)`
- `fn is_touch_transparent(self: &Self) -> bool` - This element allows touches to be passed through when a screen reader
- `fn set_touch_transparent(self: & mut Self)`
- `fn clear_touch_transparent(self: & mut Self)`
- `fn is_read_only(self: &Self) -> bool` - Use for a text widget that allows focus/selection but not input.
- `fn set_read_only(self: & mut Self)`
- `fn clear_read_only(self: & mut Self)`
- `fn is_disabled(self: &Self) -> bool` - Use for a control or group of controls that disallows input.
- `fn set_disabled(self: & mut Self)`
- `fn clear_disabled(self: & mut Self)`
- `fn is_italic(self: &Self) -> bool`
- `fn set_italic(self: & mut Self)`
- `fn clear_italic(self: & mut Self)`
- `fn clips_children(self: &Self) -> bool` - Indicates that this node clips its children, i.e. may have
- `fn set_clips_children(self: & mut Self)`
- `fn clear_clips_children(self: & mut Self)`
- `fn is_line_breaking_object(self: &Self) -> bool` - Indicates whether this node causes a hard line-break
- `fn set_is_line_breaking_object(self: & mut Self)`
- `fn clear_is_line_breaking_object(self: & mut Self)`
- `fn is_page_breaking_object(self: &Self) -> bool` - Indicates whether this node causes a page break.
- `fn set_is_page_breaking_object(self: & mut Self)`
- `fn clear_is_page_breaking_object(self: & mut Self)`
- `fn is_spelling_error(self: &Self) -> bool`
- `fn set_is_spelling_error(self: & mut Self)`
- `fn clear_is_spelling_error(self: & mut Self)`
- `fn is_grammar_error(self: &Self) -> bool`
- `fn set_is_grammar_error(self: & mut Self)`
- `fn clear_is_grammar_error(self: & mut Self)`
- `fn is_search_match(self: &Self) -> bool`
- `fn set_is_search_match(self: & mut Self)`
- `fn clear_is_search_match(self: & mut Self)`
- `fn is_suggestion(self: &Self) -> bool`
- `fn set_is_suggestion(self: & mut Self)`
- `fn clear_is_suggestion(self: & mut Self)`
- `fn previous_on_line(self: &Self) -> Option<NodeId>`
- `fn set_previous_on_line(self: & mut Self, value: NodeId)`
- `fn clear_previous_on_line(self: & mut Self)`
- `fn scroll_y(self: &Self) -> Option<f64>`
- `fn set_scroll_y(self: & mut Self, value: f64)`
- `fn clear_scroll_y(self: & mut Self)`
- `fn push_detail(self: & mut Self, item: NodeId)`
- `fn custom_actions(self: &Self) -> &[CustomAction]`
- `fn set_custom_actions<impl Into<Vec<CustomAction>>>(self: & mut Self, value: impl Trait)`
- `fn clear_custom_actions(self: & mut Self)`
- `fn member_of(self: &Self) -> Option<NodeId>`
- `fn set_member_of(self: & mut Self, value: NodeId)`
- `fn clear_member_of(self: & mut Self)`
- `fn scroll_x_min(self: &Self) -> Option<f64>`
- `fn set_scroll_x_min(self: & mut Self, value: f64)`
- `fn clear_scroll_x_min(self: & mut Self)`
- `fn strikethrough(self: &Self) -> Option<TextDecoration>`
- `fn set_strikethrough(self: & mut Self, value: TextDecoration)`
- `fn clear_strikethrough(self: & mut Self)`
- `fn controls(self: &Self) -> &[NodeId]`
- `fn set_controls<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_controls(self: & mut Self)`
- `fn error_message(self: &Self) -> Option<NodeId>`
- `fn set_error_message(self: & mut Self, value: NodeId)`
- `fn clear_error_message(self: & mut Self)`
- `fn braille_role_description(self: &Self) -> Option<&str>`
- `fn set_braille_role_description<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_braille_role_description(self: & mut Self)`
- `fn foreground_color(self: &Self) -> Option<Color>` - Foreground color.
- `fn set_foreground_color(self: & mut Self, value: Color)`
- `fn clear_foreground_color(self: & mut Self)`
- `fn word_starts(self: &Self) -> &[u8]` - For text runs, the start index of each word in characters, as defined
- `fn set_word_starts<impl Into<Box<[u8]>>>(self: & mut Self, value: impl Trait)`
- `fn clear_word_starts(self: & mut Self)`
- `fn push_to_radio_group(self: & mut Self, item: NodeId)`
- `fn column_index_text(self: &Self) -> Option<&str>`
- `fn set_column_index_text<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_column_index_text(self: & mut Self)`
- `fn color_value(self: &Self) -> Option<Color>` - For [`Role::ColorWell`], specifies the selected color.
- `fn set_color_value(self: & mut Self, value: Color)`
- `fn clear_color_value(self: & mut Self)`
- `fn owns(self: &Self) -> &[NodeId]` - As with the `aria-owns` property in ARIA, this property should be set
- `fn set_owns<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_owns(self: & mut Self)`
- `fn url(self: &Self) -> Option<&str>`
- `fn set_url<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_url(self: & mut Self)`
- `fn size_of_set(self: &Self) -> Option<usize>` - For containers like [`Role::ListBox`], specifies the total number of items.
- `fn set_size_of_set(self: & mut Self, value: usize)`
- `fn clear_size_of_set(self: & mut Self)`
- `fn inner_html(self: &Self) -> Option<&str>` - Inner HTML of an element. Only used for a top-level math element,
- `fn set_inner_html<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_inner_html(self: & mut Self)`
- `fn state_description(self: &Self) -> Option<&str>` - An optional string that may override an assistive technology's
- `fn set_state_description<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_state_description(self: & mut Self)`
- `fn column_span(self: &Self) -> Option<usize>`
- `fn set_column_span(self: & mut Self, value: usize)`
- `fn clear_column_span(self: & mut Self)`
- `fn font_family(self: &Self) -> Option<&str>` - Only present when different from parent.
- `fn set_font_family<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_font_family(self: & mut Self)`
- `fn push_described_by(self: & mut Self, item: NodeId)`
- `fn placeholder(self: &Self) -> Option<&str>` - If a text input has placeholder text, it should be exposed
- `fn set_placeholder<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_placeholder(self: & mut Self)`
- `fn column_index(self: &Self) -> Option<usize>`
- `fn set_column_index(self: & mut Self, value: usize)`
- `fn clear_column_index(self: & mut Self)`
- `fn author_id(self: &Self) -> Option<&str>` - A way for application authors to identify this node for automated
- `fn set_author_id<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_author_id(self: & mut Self)`
- `fn details(self: &Self) -> &[NodeId]`
- `fn set_details<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_details(self: & mut Self)`
- `fn keyboard_shortcut(self: &Self) -> Option<&str>` - A keystroke or sequence of keystrokes, complete with any required
- `fn set_keyboard_shortcut<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_keyboard_shortcut(self: & mut Self)`
- `fn column_count(self: &Self) -> Option<usize>`
- `fn set_column_count(self: & mut Self, value: usize)`
- `fn clear_column_count(self: & mut Self)`
- `fn font_weight(self: &Self) -> Option<f32>` - Font weight can take on any arbitrary numeric value. Increments of 100 in
- `fn set_font_weight(self: & mut Self, value: f32)`
- `fn clear_font_weight(self: & mut Self)`
- `fn label(self: &Self) -> Option<&str>` - The label of a control that can have a label. If the label is specified
- `fn set_label<impl Into<Box<str>>>(self: & mut Self, value: impl Trait)`
- `fn clear_label(self: & mut Self)`
- `fn numeric_value_jump(self: &Self) -> Option<f64>`
- `fn set_numeric_value_jump(self: & mut Self, value: f64)`
- `fn clear_numeric_value_jump(self: & mut Self)`
- `fn radio_group(self: &Self) -> &[NodeId]` - On radio buttons this should be set to a list of all of the buttons
- `fn set_radio_group<impl Into<Vec<NodeId>>>(self: & mut Self, value: impl Trait)`
- `fn clear_radio_group(self: & mut Self)`
- `fn max_numeric_value(self: &Self) -> Option<f64>`
- `fn set_max_numeric_value(self: & mut Self, value: f64)`
- `fn clear_max_numeric_value(self: & mut Self)`
- `fn is_selected(self: &Self) -> Option<bool>` - Indicates whether this node is selected or unselected.
- `fn set_selected(self: & mut Self, value: bool)`
- `fn clear_selected(self: & mut Self)`
- `fn numeric_value(self: &Self) -> Option<f64>`
- `fn set_numeric_value(self: & mut Self, value: f64)`
- `fn clear_numeric_value(self: & mut Self)`
- `fn character_widths(self: &Self) -> Option<&[f32]>` - For text runs, this is the advance width of each character,
- `fn set_character_widths<impl Into<Box<[f32]>>>(self: & mut Self, value: impl Trait)`
- `fn clear_character_widths(self: & mut Self)`
- `fn push_flow_to(self: & mut Self, item: NodeId)`

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::NodeId

*Struct*

The stable identity of a [`Node`], unique within the node's tree.

Each tree (root or subtree) has its own independent ID space. The same
`NodeId` value can exist in different trees without conflict. When working
with multiple trees, the combination of `NodeId` and [`TreeId`] uniquely
identifies a node.

**Tuple Struct**: `(NodeIdContent)`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **From**
  - `fn from(inner: NodeIdContent) -> Self`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::NodeIdContent

*Type Alias*: `u64`



## accesskit::Orientation

*Enum*

**Variants:**
- `Horizontal` - E.g. most toolbars and separators.
- `Vertical` - E.g. menu or combo box.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::Role

*Enum*

The type of an accessibility node.

The majority of these roles come from the ARIA specification. Reference
the latest draft for proper usage.

Like the AccessKit schema as a whole, this list is largely taken
from Chromium. However, unlike Chromium's alphabetized list, this list
is ordered roughly by expected usage frequency (with the notable exception
of [`Role::Unknown`]). This is more efficient in serialization formats
where integers use a variable-length encoding.

**Variants:**
- `Unknown`
- `TextRun`
- `Cell`
- `Label`
- `Image`
- `Link`
- `Row`
- `ListItem`
- `ListMarker` - Contains the bullet, number, or other marker for a list item.
- `TreeItem`
- `ListBoxOption`
- `MenuItem`
- `MenuListOption`
- `Paragraph`
- `GenericContainer` - A generic container that should be ignored by assistive technologies
- `CheckBox`
- `RadioButton`
- `TextInput`
- `Button`
- `DefaultButton`
- `Pane`
- `RowHeader`
- `ColumnHeader`
- `RowGroup`
- `List`
- `Table`
- `LayoutTableCell`
- `LayoutTableRow`
- `LayoutTable`
- `Switch`
- `Menu`
- `MultilineTextInput`
- `SearchInput`
- `DateInput`
- `DateTimeInput`
- `WeekInput`
- `MonthInput`
- `TimeInput`
- `EmailInput`
- `NumberInput`
- `PasswordInput`
- `PhoneNumberInput`
- `UrlInput`
- `Abbr`
- `Alert`
- `AlertDialog`
- `Application`
- `Article`
- `Audio`
- `Banner`
- `Blockquote`
- `Canvas`
- `Caption`
- `Caret`
- `Code`
- `ColorWell`
- `ComboBox`
- `EditableComboBox`
- `Complementary`
- `Comment`
- `ContentDeletion`
- `ContentInsertion`
- `ContentInfo`
- `Definition`
- `DescriptionList`
- `Details`
- `Dialog`
- `DisclosureTriangle`
- `Document`
- `EmbeddedObject`
- `Emphasis`
- `Feed`
- `FigureCaption`
- `Figure`
- `Footer`
- `Form`
- `Grid`
- `GridCell`
- `Group`
- `Header`
- `Heading`
- `Iframe`
- `IframePresentational`
- `ImeCandidate`
- `Keyboard`
- `Legend`
- `LineBreak`
- `ListBox`
- `Log`
- `Main`
- `Mark`
- `Marquee`
- `Math`
- `MenuBar`
- `MenuItemCheckBox`
- `MenuItemRadio`
- `MenuListPopup`
- `Meter`
- `Navigation`
- `Note`
- `PluginObject`
- `ProgressIndicator`
- `RadioGroup`
- `Region`
- `RootWebArea`
- `Ruby`
- `RubyAnnotation`
- `ScrollBar`
- `ScrollView`
- `Search`
- `Section`
- `SectionFooter`
- `SectionHeader`
- `Slider`
- `SpinButton`
- `Splitter`
- `Status`
- `Strong`
- `Suggestion`
- `SvgRoot`
- `Tab`
- `TabList`
- `TabPanel`
- `Term`
- `Time`
- `Timer`
- `TitleBar`
- `Toolbar`
- `Tooltip`
- `Tree`
- `TreeGrid`
- `Video`
- `WebView`
- `Window`
- `PdfActionableHighlight`
- `PdfRoot`
- `GraphicsDocument`
- `GraphicsObject`
- `GraphicsSymbol`
- `DocAbstract`
- `DocAcknowledgements`
- `DocAfterword`
- `DocAppendix`
- `DocBackLink`
- `DocBiblioEntry`
- `DocBibliography`
- `DocBiblioRef`
- `DocChapter`
- `DocColophon`
- `DocConclusion`
- `DocCover`
- `DocCredit`
- `DocCredits`
- `DocDedication`
- `DocEndnote`
- `DocEndnotes`
- `DocEpigraph`
- `DocEpilogue`
- `DocErrata`
- `DocExample`
- `DocFootnote`
- `DocForeword`
- `DocGlossary`
- `DocGlossRef`
- `DocIndex`
- `DocIntroduction`
- `DocNoteRef`
- `DocNotice`
- `DocPageBreak`
- `DocPageFooter`
- `DocPageHeader`
- `DocPageList`
- `DocPart`
- `DocPreface`
- `DocPrologue`
- `DocPullquote`
- `DocQna`
- `DocSubtitle`
- `DocTip`
- `DocToc`
- `ListGrid` - Behaves similar to an ARIA grid but is primarily used by Chromium's
- `Terminal` - This is just like a multi-line document, but signals that assistive

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Default**
  - `fn default() -> Self`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::ScrollHint

*Enum*

A suggestion about where the node being scrolled into view should be
positioned relative to the edges of the scrollable container.

**Variants:**
- `TopLeft`
- `BottomRight`
- `TopEdge`
- `BottomEdge`
- `LeftEdge`
- `RightEdge`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::ScrollUnit

*Enum*

The amount by which to scroll in the direction specified by one of the
`Scroll` actions.

**Variants:**
- `Item` - A single item of a list, line of text (for vertical scrolling),
- `Page` - The amount of content that fits in the viewport.

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`



## accesskit::SortDirection

*Enum*

**Variants:**
- `Ascending`
- `Descending`
- `Other`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::TextAlign

*Enum*

**Variants:**
- `Left`
- `Right`
- `Center`
- `Justify`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::TextDecoration

*Struct*

The style and color for a type of text decoration.

**Fields:**
- `style: TextDecorationStyle`
- `color: Color`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::TextDecorationStyle

*Enum*

**Variants:**
- `Solid`
- `Dotted`
- `Dashed`
- `Double`
- `Wavy`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::TextDirection

*Enum*

**Variants:**
- `LeftToRight`
- `RightToLeft`
- `TopToBottom`
- `BottomToTop`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::TextPosition

*Struct*

**Fields:**
- `node: NodeId` - The node's role must be [`Role::TextRun`].
- `character_index: usize` - The index of an item in [`Node::character_lengths`], or the length

**Traits:** Copy, Eq

**Trait Implementations:**

- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`



## accesskit::TextSelection

*Struct*

**Fields:**
- `anchor: TextPosition` - The position where the selection started, and which does not change
- `focus: TextPosition` - The active end of the selection, which changes as the selection

**Traits:** Copy, Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::Toggled

*Enum*

**Variants:**
- `False`
- `True`
- `Mixed`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **From**
  - `fn from(b: bool) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::Tree

*Struct*

The data associated with an accessibility tree that's global to the
tree and not associated with any particular node.

**Fields:**
- `root: NodeId` - The identifier of the tree's root node.
- `toolkit_name: Option<alloc::string::String>` - The name of the UI toolkit in use.
- `toolkit_version: Option<alloc::string::String>` - The version of the UI toolkit.

**Methods:**

- `fn new(root: NodeId) -> Tree`

**Traits:** Eq

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::TreeId

*Struct*

The stable identity of a [`Tree`].

Use [`TreeId::ROOT`] for the main/root tree. For subtrees, use a random
UUID (version 4) to avoid collisions between independently created trees.

**Tuple Struct**: `(Uuid)`

**Methods:**


**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



## accesskit::TreeUpdate

*Struct*

A serializable representation of an atomic change to a [`Tree`].

The sender and receiver must be in sync; the update is only meant
to bring the tree from a specific previous state into its next state.
Trying to apply it to the wrong tree should immediately panic.

Note that for performance, an update should only include nodes that are
new or changed. AccessKit platform adapters will avoid raising extraneous
events for nodes that have not changed since the previous update,
but there is still a cost in processing these nodes and replacing
the previous instances.

**Fields:**
- `nodes: alloc::vec::Vec<(NodeId, Node)>` - Zero or more new or updated nodes. Order doesn't matter.
- `tree: Option<Tree>` - Rarely updated information about the tree as a whole. This may be omitted
- `tree_id: TreeId` - The identifier of the tree that this update applies to.
- `focus: NodeId` - The node within this tree that has keyboard focus when the native

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit::VerticalOffset

*Enum*

**Variants:**
- `Subscript`
- `Superscript`

**Traits:** Copy, Eq

**Trait Implementations:**

- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`



