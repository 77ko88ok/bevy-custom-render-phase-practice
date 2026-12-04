**gltf_json > root**

# Module: root

## Contents

**Structs**

- [`Index`](#index) - Represents an offset into a vector of type `T` owned by the root glTF object.
- [`Root`](#root) - The root object of a glTF 2.0 asset.

**Traits**

- [`Get`](#get) - Helper trait for retrieving top-level objects by a universal identifier.

---

## gltf_json::root::Get

*Trait*

Helper trait for retrieving top-level objects by a universal identifier.

**Methods:**

- `get`: Retrieves a single value at the given index.



## gltf_json::root::Index

*Struct*

Represents an offset into a vector of type `T` owned by the root glTF object.

This type may be used with the following functions:

* [`Root::get()`] to retrieve objects from [`Root`].
* [`Root::push()`] to add new objects to [`Root`].

**Generic Parameters:**
- T

**Tuple Struct**: `()`

**Methods:**

- `fn push(vec: & mut Vec<T>, value: T) -> Index<T>` - Given a vector of glTF objects, call [`Vec::push()`] to insert it into the vector,
- `fn new(value: u32) -> Self` - Creates a new `Index` representing an offset into an array containing `T`.
- `fn value(self: &Self) -> usize` - Returns the internal offset value.

**Traits:** Eq, Copy

**Trait Implementations:**

- **Hash**
  - `fn hash<H>(self: &Self, state: & mut H)`
- **Validate**
  - `fn validate<P, R>(self: &Self, root: &Root, path: P, report: & mut R)`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **Ord**
  - `fn cmp(self: &Self, other: &Self) -> std::cmp::Ordering`
- **Debug**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Serialize**
  - `fn serialize<S>(self: &Self, serializer: S) -> Result<<S as >::Ok, <S as >::Error>`
- **PartialOrd**
  - `fn partial_cmp(self: &Self, other: &Self) -> Option<std::cmp::Ordering>`
- **PartialEq**
  - `fn eq(self: &Self, other: &Self) -> bool`
- **Display**
  - `fn fmt(self: &Self, f: & mut fmt::Formatter) -> fmt::Result`
- **Deserialize**
  - `fn deserialize<D>(deserializer: D) -> Result<Self, <D as >::Error>`



## gltf_json::root::Root

*Struct*

The root object of a glTF 2.0 asset.

**Fields:**
- `accessors: Vec<crate::Accessor>` - An array of accessors.
- `animations: Vec<crate::Animation>` - An array of keyframe animations.
- `asset: crate::Asset` - Metadata about the glTF asset.
- `buffers: Vec<crate::Buffer>` - An array of buffers.
- `buffer_views: Vec<buffer::View>` - An array of buffer views.
- `scene: Option<Index<crate::Scene>>` - The default scene.
- `extensions: Option<extensions::root::Root>` - Extension specific data.
- `extras: crate::Extras` - Optional application specific data.
- `extensions_used: Vec<String>` - Names of glTF extensions used somewhere in this asset.
- `extensions_required: Vec<String>` - Names of glTF extensions required to properly load this asset.
- `cameras: Vec<crate::Camera>` - An array of cameras.
- `images: Vec<crate::Image>` - An array of images.
- `materials: Vec<crate::Material>` - An array of materials.
- `meshes: Vec<crate::Mesh>` - An array of meshes.
- `nodes: Vec<crate::Node>` - An array of nodes.
- `samplers: Vec<texture::Sampler>` - An array of samplers.
- `scenes: Vec<crate::Scene>` - An array of scenes.
- `skins: Vec<crate::Skin>` - An array of skins.
- `textures: Vec<crate::Texture>` - An array of textures.

**Methods:**

- `fn get<T>(self: &Self, index: Index<T>) -> Option<&T>` - Returns a single item from the root object.
- `fn push<T>(self: & mut Self, value: T) -> Index<T>` - Insert the given value into this (as via [`Vec::push()`]), then return the [`Index`] to it.
- `fn from_str(str_: &str) -> Result<Self, Error>` - Deserialize from a JSON string slice.
- `fn from_slice(slice: &[u8]) -> Result<Self, Error>` - Deserialize from a JSON byte slice.
- `fn from_reader<R>(reader: R) -> Result<Self, Error>` - Deserialize from a stream of JSON.
- `fn to_string(self: &Self) -> Result<String, Error>` - Serialize as a `String` of JSON.
- `fn to_string_pretty(self: &Self) -> Result<String, Error>` - Serialize as a pretty-printed `String` of JSON.
- `fn to_value(self: &Self) -> Result<Value, Error>` - Serialize as a generic JSON value.
- `fn to_vec(self: &Self) -> Result<Vec<u8>, Error>` - Serialize as a JSON byte vector.
- `fn to_vec_pretty(self: &Self) -> Result<Vec<u8>, Error>` - Serialize as a pretty-printed JSON byte vector.
- `fn to_writer<W>(self: &Self, writer: W) -> Result<(), Error>` - Serialize as a JSON byte writertor.
- `fn to_writer_pretty<W>(self: &Self, writer: W) -> Result<(), Error>` - Serialize as a pretty-printed JSON byte writertor.

**Trait Implementations:**

- **AsRef**
  - `fn as_ref(self: &Self) -> &[Buffer]`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Skin>`
- **Default**
  - `fn default() -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Mesh>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<buffer::View>`
- **Get**
  - `fn get(self: &Self, index: Index<Image>) -> Option<&Image>`
- **Get**
  - `fn get(self: &Self, index: Index<Camera>) -> Option<&Camera>`
- **Validate**
  - `fn validate<P, R>(self: &Self, _root: &crate::Root, _path: P, _report: & mut R)`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[texture::Sampler]`
- **Get**
  - `fn get(self: &Self, index: Index<Texture>) -> Option<&Texture>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Image]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Animation]`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Scene>`
- **Clone**
  - `fn clone(self: &Self) -> Self`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Material>`
- **Get**
  - `fn get(self: &Self, index: Index<Buffer>) -> Option<&Buffer>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Buffer>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Texture]`
- **Deserialize**
  - `fn deserialize<__D>(__deserializer: __D) -> _serde::__private229::Result<Self, <__D as >::Error>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Node]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Camera]`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Accessor]`
- **Get**
  - `fn get(self: &Self, id: crate::Index<crate::extensions::scene::khr_lights_punctual::Light>) -> Option<&crate::extensions::scene::khr_lights_punctual::Light>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<texture::Sampler>`
- **Get**
  - `fn get(self: &Self, index: Index<Animation>) -> Option<&Animation>`
- **Get**
  - `fn get(self: &Self, index: Index<Material>) -> Option<&Material>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Image>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Animation>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Skin]`
- **Debug**
  - `fn fmt(self: &Self, f: & mut $crate::fmt::Formatter) -> $crate::fmt::Result`
- **Get**
  - `fn get(self: &Self, index: Index<Node>) -> Option<&Node>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Mesh]`
- **Get**
  - `fn get(self: &Self, index: Index<texture::Sampler>) -> Option<&texture::Sampler>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[buffer::View]`
- **Get**
  - `fn get(self: &Self, index: Index<buffer::View>) -> Option<&buffer::View>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Texture>`
- **Serialize**
  - `fn serialize<__S>(self: &Self, __serializer: __S) -> _serde::__private229::Result<<__S as >::Ok, <__S as >::Error>`
- **Get**
  - `fn get(self: &Self, index: Index<Scene>) -> Option<&Scene>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Node>`
- **Get**
  - `fn get(self: &Self, index: Index<Skin>) -> Option<&Skin>`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Camera>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[crate::extensions::scene::khr_lights_punctual::Light]`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<Accessor>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Scene]`
- **AsMut**
  - `fn as_mut(self: & mut Self) -> & mut Vec<crate::extensions::scene::khr_lights_punctual::Light>`
- **Get**
  - `fn get(self: &Self, index: Index<Mesh>) -> Option<&Mesh>`
- **AsRef**
  - `fn as_ref(self: &Self) -> &[Material]`
- **Get**
  - `fn get(self: &Self, index: Index<Accessor>) -> Option<&Accessor>`



