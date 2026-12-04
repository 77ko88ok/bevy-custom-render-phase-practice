**font_types > tag > Tag**

# Module: tag::Tag

## Contents

**Functions**

- [`new`](#new) - Construct a `Tag` from raw bytes.
- [`new_checked`](#new_checked) - Attempt to create a `Tag` from raw bytes.
- [`validate`](#validate) - Check that the tag conforms with the spec.

---

## font_types::tag::Tag::new

*Function*

Construct a `Tag` from raw bytes.

This does not perform any validation; use [`Tag::new_checked`] for a
constructor that validates input.

```rust
fn new(src: &[u8; 4]) -> Tag
```



## font_types::tag::Tag::new_checked

*Function*

Attempt to create a `Tag` from raw bytes.

The slice must contain between 1 and 4 bytes, each in the printable
ascii range (`0x20..=0x7E`).

If the input has fewer than four bytes, it will be padded with spaces.

This method returns an [`InvalidTag`] error if the tag does conform to
the spec.

```rust
fn new_checked(src: &[u8]) -> Result<Self, InvalidTag>
```



## font_types::tag::Tag::validate

*Function*

Check that the tag conforms with the spec.

This is intended for use during things like sanitization or lint passes
on existing fonts; if you are creating a new tag, you should prefer
[`Tag::new_checked`].

Specifically, this checks the following conditions

- the tag is not empty
- the tag contains only characters in the printable ascii range (`0x20..=0x1F`)
- the tag does not begin with a space
- the tag does not contain any non-space characters after the first space

```rust
fn validate(self: Self) -> Result<(), InvalidTag>
```



