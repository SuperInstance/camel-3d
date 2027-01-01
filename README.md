# camel-3d

camel-3d tells you which way four integer points turn in three-dimensional
space. It returns the sign of the tetrahedron they span: `-1`, `0`, or `1`.
A floating-point filter decides most queries. When the filter cannot certify
the sign, an exact integer expansion decides. If that expansion does not fit
in a 128-bit integer, the call returns a typed overflow instead of a guess.

The crate has no dependencies and forbids unsafe code. Coordinates are plain
`i64` values. Any fixed-point scaling of real-world units is the caller's
choice.

```rust
use camel_3d::{orient3d, orient3d_exact, Pt3};

let a = Pt3::new(0, 0, 0);
let b = Pt3::new(1, 0, 0);
let c = Pt3::new(0, 1, 0);
let d = Pt3::new(0, 0, 1);

assert_eq!(orient3d(a, b, c, d), Ok(-1));
assert_eq!(orient3d_exact(a, b, c, d), Ok(-1));
assert_eq!(orient3d(b, a, c, d), Ok(1));
```

## What it does not claim

There is no arbitrary-precision fallback. Overflow is reported, not repaired.
Exact orientation is not claimed for every `i64` input.

This crate is not CGAL. A literal C++ CGAL EPICK timing comparison is not
part of the published claim. The repository records a same-language adaptive
baseline with its own bounded scope; that baseline is a separate measurement,
not a CGAL stand-in.

## License

Licensed under either of Apache License, Version 2.0 or MIT license at your
option.
