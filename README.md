# `cpproio`

[![Crates.io](https://img.shields.io/crates/v/cpproio.svg)](https://crates.io/crates/cpproio)
[![docs.rs](https://img.shields.io/docsrs/cpproio)](https://docs.rs/cpproio)

A lightweight library providing I/O functionalities for competitive programming in Rust

## Introduction
Inspired by [proconio](https://crates.io/crates/proconio), this crate makes inputting
from `stdin` (or other sources like files) for competitive programming easier through
the `input!` macro.

```rust
use cpproio::{arr, input, AutoSource, Source};
use cpproio::marker::Usize1;
use std::io::Cursor;

let mut source = AutoSource::new(Cursor::new("3 3\n1 2\n2 3\n3 1"));

input! {
    &mut source,
    n: usize,
    m: usize,
    dyn edges: arr!((Usize1, Usize1); m),
}

assert_eq!(n, 3);
assert_eq!(m, 3);
assert_eq!(edges, vec![(0, 1), (1, 2), (2, 0)]);
```

## Features
- Supports different input sources, like stdin or files, and read either line by
line or all at once.
- Input is read directly from the source as bytes - (mostly) no UTF-8 validation
overhead.
- Can parse a wide variety of types, with either `Readable` or `DynReadable`.
- Bad inputs may panic instead of returning `Err`, since inputs in competitive
programming are almost always well formed, and bad input is most likely a bug, which
is rarely handled.
- Since input is almost always well formed, bad inputs will panic in debug builds,
but may skip input validity checks in release builds for performance.

Read [documentation](https://docs.rs/cpproio/latest/cpproio/) for more details.

## License
`cpproio` is dual licensed under the [MIT](https://opensource.org/license/MIT) and
[Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0.txt) license, at your option.
