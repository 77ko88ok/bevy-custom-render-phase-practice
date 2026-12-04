**accesskit_consumer > node**

# Module: node

## Contents

**Structs**

- [`Node`](#node)
- [`NodeId`](#nodeid)

---

## accesskit_consumer::node::Node

*Struct*

**Generic Parameters:**
- 'a

**Fields:**
- `tree_state: &'a crate::tree::State`

**Methods:**

- `fn is_italic(self: &Self) -> bool`
- `fn text_direction(self: &Self) -> Option<TextDirection>`
- `fn font_family(self: &Self) -> Option<&'a str>`
- `fn language(self: &Self) -> Option<&'a str>`
- `fn font_size(self: &Self) -> Option<f32>`
- `fn font_weight(self: &Self) -> Option<f32>`
- `fn background_color(self: &Self) -> Option<Color>`
- `fn foreground_color(self: &Self) -> Option<Color>`
- `fn overline(self: &Self) -> Option<TextDecoration>`
- `fn strikethrough(self: &Self) -> Option<TextDecoration>`
- `fn underline(self: &Self) -> Option<TextDecoration>`
- `fn text_align(self: &Self) -> Option<TextAlign>`
- `fn vertical_offset(self: &Self) -> Option<VerticalOffset>`
- `fn data(self: &Self) -> &'a NodeData`
- `fn is_focused(self: &Self) -> bool`
- `fn is_focused_in_tree(self: &Self) -> bool`
- `fn is_focusable<impl Fn(&Node) -> FilterResult>(self: &Self, parent_filter: &impl Trait) -> bool`
- `fn is_root(self: &Self) -> bool`
- `fn is_graft(self: &Self) -> bool` - Returns true if this node is a graft node (has a tree_id property set).
- `fn parent_id(self: &Self) -> Option<NodeId>`
- `fn parent(self: &Self) -> Option<Node<'a>>`
- `fn filtered_parent<impl Fn(&Node) -> FilterResult>(self: &Self, filter: &impl Trait) -> Option<Node<'a>>`
- `fn parent_and_index(self: Self) -> Option<(Node<'a>, usize)>`
- `fn child_ids(self: &Self) -> impl Trait`
- `fn children(self: &Self) -> impl Trait`
- `fn filtered_children<F>(self: &Self, filter: F) -> impl Trait`
- `fn following_sibling_ids(self: &Self) -> impl Trait`
- `fn following_siblings(self: &Self) -> impl Trait`
- `fn following_filtered_siblings<F>(self: &Self, filter: F) -> impl Trait`
- `fn preceding_sibling_ids(self: &Self) -> impl Trait`
- `fn preceding_siblings(self: &Self) -> impl Trait`
- `fn preceding_filtered_siblings<F>(self: &Self, filter: F) -> impl Trait`
- `fn deepest_first_child(self: Self) -> Option<Node<'a>>`
- `fn deepest_first_filtered_child<impl Fn(&Node) -> FilterResult>(self: &Self, filter: &impl Trait) -> Option<Node<'a>>`
- `fn deepest_last_child(self: Self) -> Option<Node<'a>>`
- `fn deepest_last_filtered_child<impl Fn(&Node) -> FilterResult>(self: &Self, filter: &impl Trait) -> Option<Node<'a>>`
- `fn is_descendant_of(self: &Self, ancestor: &Node) -> bool`
- `fn direct_transform(self: &Self) -> Affine` - Returns the transform defined directly on this node, or the identity
- `fn transform(self: &Self) -> Affine` - Returns the combined affine transform of this node and its ancestors,
- `fn raw_bounds(self: &Self) -> Option<Rect>`
- `fn has_bounds(self: &Self) -> bool`
- `fn bounding_box(self: &Self) -> Option<Rect>` - Returns the node's transformed bounding box relative to the tree's
- `fn node_at_point<impl Fn(&Node) -> FilterResult>(self: &Self, point: Point, filter: &impl Trait) -> Option<Node<'a>>` - Returns the deepest filtered node, either this node or a descendant,
- `fn id(self: &Self) -> NodeId`
- `fn locate(self: &Self) -> (LocalNodeId, TreeId)`
- `fn role(self: &Self) -> Role`
- `fn role_description(self: &Self) -> Option<&str>`
- `fn has_role_description(self: &Self) -> bool`
- `fn is_live_atomic(self: &Self) -> bool`
- `fn is_busy(self: &Self) -> bool`
- `fn column_index_text(self: &Self) -> Option<&str>`
- `fn row_index_text(self: &Self) -> Option<&str>`
- `fn braille_label(self: &Self) -> Option<&str>`
- `fn has_braille_label(self: &Self) -> bool`
- `fn braille_role_description(self: &Self) -> Option<&str>`
- `fn has_braille_role_description(self: &Self) -> bool`
- `fn aria_current(self: &Self) -> Option<AriaCurrent>`
- `fn has_popup(self: &Self) -> Option<HasPopup>`
- `fn is_hidden(self: &Self) -> bool`
- `fn level(self: &Self) -> Option<usize>`
- `fn is_disabled(self: &Self) -> bool`
- `fn is_read_only(self: &Self) -> bool`
- `fn is_read_only_or_disabled(self: &Self) -> bool`
- `fn toggled(self: &Self) -> Option<Toggled>`
- `fn numeric_value(self: &Self) -> Option<f64>`
- `fn min_numeric_value(self: &Self) -> Option<f64>`
- `fn max_numeric_value(self: &Self) -> Option<f64>`
- `fn numeric_value_step(self: &Self) -> Option<f64>`
- `fn numeric_value_jump(self: &Self) -> Option<f64>`
- `fn clips_children(self: &Self) -> bool`
- `fn scroll_x(self: &Self) -> Option<f64>`
- `fn scroll_x_min(self: &Self) -> Option<f64>`
- `fn scroll_x_max(self: &Self) -> Option<f64>`
- `fn scroll_y(self: &Self) -> Option<f64>`
- `fn scroll_y_min(self: &Self) -> Option<f64>`
- `fn scroll_y_max(self: &Self) -> Option<f64>`
- `fn is_text_input(self: &Self) -> bool`
- `fn is_multiline(self: &Self) -> bool`
- `fn orientation(self: &Self) -> Option<Orientation>`
- `fn is_dialog(self: &Self) -> bool`
- `fn is_modal(self: &Self) -> bool`
- `fn is_clickable<impl Fn(&Node) -> FilterResult>(self: &Self, parent_filter: &impl Trait) -> bool`
- `fn is_selectable(self: &Self) -> bool`
- `fn is_multiselectable(self: &Self) -> bool`
- `fn size_of_set_from_container<impl Fn(&Node) -> FilterResult>(self: &Self, filter: &impl Trait) -> Option<usize>`
- `fn size_of_set(self: &Self) -> Option<usize>`
- `fn position_in_set(self: &Self) -> Option<usize>`
- `fn sort_direction(self: &Self) -> Option<SortDirection>`
- `fn supports_toggle(self: &Self) -> bool`
- `fn supports_expand_collapse(self: &Self) -> bool`
- `fn is_invocable<impl Fn(&Node) -> FilterResult>(self: &Self, parent_filter: &impl Trait) -> bool`
- `fn supports_action<impl Fn(&Node) -> FilterResult>(self: &Self, action: Action, parent_filter: &impl Trait) -> bool`
- `fn supports_increment<impl Fn(&Node) -> FilterResult>(self: &Self, parent_filter: &impl Trait) -> bool`
- `fn supports_decrement<impl Fn(&Node) -> FilterResult>(self: &Self, parent_filter: &impl Trait) -> bool`
- `fn supports_text_ranges(self: &Self) -> bool`
- `fn document_start(self: &Self) -> Position<'a>`
- `fn document_end(self: &Self) -> Position<'a>`
- `fn document_range(self: &Self) -> Range`
- `fn has_text_selection(self: &Self) -> bool`
- `fn text_selection(self: &Self) -> Option<Range>`
- `fn text_selection_anchor(self: &Self) -> Option<Position>`
- `fn text_selection_focus(self: &Self) -> Option<Position>`
- `fn text_position_at_point(self: &Self, point: Point) -> Position` - Returns the nearest text position to the given point
- `fn line_range_from_index(self: &Self, line_index: usize) -> Option<Range>`
- `fn text_position_from_global_usv_index(self: &Self, index: usize) -> Option<Position>`
- `fn text_position_from_global_utf16_index(self: &Self, index: usize) -> Option<Position>`
- `fn labelled_by(self: &Self) -> impl Trait`
- `fn label_comes_from_value(self: &Self) -> bool`
- `fn label(self: &Self) -> Option<String>`
- `fn has_label(self: &Self) -> bool`
- `fn write_label<W>(self: &Self, writer: W) -> Result<bool, fmt::Error>`
- `fn description(self: &Self) -> Option<String>`
- `fn has_description(self: &Self) -> bool`
- `fn url(self: &Self) -> Option<&str>`
- `fn supports_url(self: &Self) -> bool`
- `fn placeholder(self: &Self) -> Option<&str>`
- `fn value(self: &Self) -> Option<String>`
- `fn write_value<W>(self: &Self, writer: W) -> Result<bool, fmt::Error>`
- `fn has_value(self: &Self) -> bool`
- `fn is_read_only_supported(self: &Self) -> bool`
- `fn should_have_read_only_state_by_default(self: &Self) -> bool`
- `fn is_required(self: &Self) -> bool`
- `fn live(self: &Self) -> Live`
- `fn is_selected(self: &Self) -> Option<bool>`
- `fn is_touch_transparent(self: &Self) -> bool`
- `fn is_item_like(self: &Self) -> bool`
- `fn is_container_with_selectable_children(self: &Self) -> bool`
- `fn controls(self: &Self) -> impl Trait`
- `fn active_descendant(self: &Self) -> Option<Node<'a>>`
- `fn raw_text_selection(self: &Self) -> Option<&TextSelection>`
- `fn raw_value(self: &Self) -> Option<&str>`
- `fn author_id(self: &Self) -> Option<&str>`
- `fn class_name(self: &Self) -> Option<&str>`
- `fn index_path(self: &Self) -> Vec<usize>`
- `fn relative_index_path(self: &Self, ancestor_id: NodeId) -> Vec<usize>`
- `fn selection_container<impl Fn(&Node) -> FilterResult>(self: &Self, filter: &impl Trait) -> Option<Node<'a>>`
- `fn items<F>(self: &Self, filter: F) -> impl Trait`

**Traits:** Copy

**Trait Implementations:**

- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Clone**
  - `fn clone(self: &Self) -> Self`



## accesskit_consumer::node::NodeId

*Struct*

**Tuple Struct**: `()`

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<__H>(self: &Self, state: & mut __H)`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> $crate::option::Option<$crate::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> $crate::cmp::Ordering`



