# const_soft_float

# Rust float-point in constant context

Features:
* `no_std`
* `const_trait_impl`
* `const_mut_refs`

work in `stable`:
```
# use const_soft_float::soft_f32::SoftF32;
const fn const_f32_add(a: f32, b: f32) -> f32 {
    SoftF32(a).add(SoftF32(b)).to_f32()
}
```


with `const_trait_impl` usage (requires `nightly`):
```
# cfg_if::cfg_if! {
# if #[cfg(nightly)] {
# #![feature(const_trait_impl)]
# use const_soft_float::soft_f32::SoftF32;
const fn const_f32_add(a: f32, b: f32) -> f32 {
    (SoftF32(a) + SoftF32(b)).to_f32()
}
# }
# }
```

with `const_mut_refs` usage (requires `nightly`):
```
# cfg_if::cfg_if! {
# if #[cfg(nightly)] {
# #![feature(const_trait_impl)]
# #![feature(const_mut_refs)]
# use const_soft_float::soft_f32::SoftF32;
const fn const_f32_add(a: f32, b: f32) -> f32 {
    let mut x = SoftF32(a);
    x += SoftF32(b);
    x.to_f32()
}
# }
# }
```



## Modules

### [`const_soft_float`](const_soft_float.md)

*2 modules*

### [`soft_f32`](soft_f32.md)

*1 struct, 13 modules*

### [`soft_f32::cos`](soft_f32/cos.md)

*1 function*

### [`soft_f32::floor`](soft_f32/floor.md)

*1 function*

### [`soft_f32::sin`](soft_f32/sin.md)

*1 function*

### [`soft_f64`](soft_f64.md)

*1 struct, 13 modules*

### [`soft_f64::floor`](soft_f64/floor.md)

*1 function*

