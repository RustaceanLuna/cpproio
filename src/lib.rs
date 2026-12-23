//! # `cpproio`
//! A lightweight library providing I/O functionalities for competitive programming
//! in Rust
//!
//! ## Introduction
//! This crate makes inputting from `stdin` (or other sources like files) for
//! competitive programming easier with the [`input!`] macro and the [`Readable`]
//! and [`DynReadable`] traits.
//!
//! This crate provides [`FullSource`] and [`LineSource`], both implementing the
//! [`Source`] trait. There is also [`AutoSource`] which alias to either sources
//! depending on build profile. Check their documentation for more details.
//!
//! There are 2 traits for reading values from tokens:
//! - [`Readable`]: reads the value based on the type (like scalar types, tuples
//! or fixed sized arrays).
//! - [`DynReadable`]: reads the value with runtime configurations (like variable
//! sized arrays or graphs).
//!
//! Check their documentation for built-in implementations.
//!
//! There are also marker types in [`crate::marker`] that can help with other
//! common reading logic in competitive programming.
//!
//! ## Usage
//! This crate's main feature is the [`input!`] macro, which allows parsing values
//! from an input source in a concise, declarative way.
//!
//! ```
//! use cpproio::{arr, input, FullSource, Source};
//! use cpproio::marker::Usize1;
//! use std::io::Cursor;
//!
//! let mut source = FullSource::new(Cursor::new("2 5 3\n1 2 3 4 5"));
//!
//! input! {
//!     &mut source,
//!     mut x: i64,
//! }
//!
//! x *= x;
//!
//! input! {
//!     &mut source,
//!     n: usize,
//!     k: Usize1,
//!     mut dyn a: arr!(i64; n),
//! }
//! a[k] -= x;
//!
//! assert_eq!(x, 4);
//! assert_eq!(a, vec![1, 2, -1, 4, 5]);
//! ```
//!
//! In the above code, `x`, `n`, `k` and `a` are declared, with `x` and `a` being
//! `mut` and `a` is read as a variable-sized array with the `dyn` keyword. Their
//! values are parsed using tokens from `source`. Additionally, [`input!`] can be
//! called multiple times.
//!
//! ## Error handling
//! As stated in [`README.md`](./README.md), in competitive programming, bad inputs
//! are almost always bugs, and there's usually no error handling, so they will not
//! return [`Err`] for further error propagation and handling.
//!
//! Bad inputs may panic in debug builds. However, since input in competitive
//! programming are usually well formed, some input validations may be stripped in
//! release builds for performance (still memory safe - not UB). If the submission
//! somehow encounters bad input, it will either panic (for validations required
//! for safety) or give wrong values.

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct _ReadmeDoctest;

pub mod marker;
mod readable;

pub use readable::{DynReadable, Readable};
use std::io::{BufRead, BufReader, Read, Split};
use std::marker::PhantomData;

fn find_non_whitespace(bytes: &[u8]) -> usize {
    for (i, byte) in bytes.iter().enumerate() {
        if !byte.is_ascii_whitespace() {
            return i;
        }
    }
    bytes.len()
}

fn find_whitespace(bytes: &[u8]) -> usize {
    for (i, byte) in bytes.iter().enumerate() {
        if byte.is_ascii_whitespace() {
            return i;
        }
    }
    bytes.len()
}

struct Tokens {
    data: Vec<u8>,
    cursor: usize,
}

impl Tokens {
    fn new(data: Vec<u8>) -> Self {
        let cursor = find_non_whitespace(&data);
        Self { data, cursor }
    }

    fn data(&self) -> &[u8] {
        &self.data[self.cursor..]
    }

    fn is_empty(&self) -> bool {
        self.cursor >= self.data.len()
    }

    fn next_token(&mut self) -> Option<&[u8]> {
        if self.is_empty() {
            return None;
        }

        let data = self.data();
        let start = self.cursor;
        let len = find_whitespace(data);
        self.cursor += len;
        self.cursor += find_non_whitespace(self.data());
        Some(&self.data[start..(start + len)])
    }

    fn next_line(&mut self) -> Option<&[u8]> {
        if self.is_empty() {
            return None;
        }

        let data = self.data();
        let line_feed = {
            let mut i = 0;
            while i < data.len() {
                if data[i] == b'\n' {
                    break;
                }
                i += 1;
            }
            i
        };

        // Handle CRLF
        let len = line_feed - (line_feed > 0 && data[line_feed] == b'\r') as usize;
        let start = self.cursor;
        self.cursor += len;
        self.cursor += find_non_whitespace(self.data());
        Some(&self.data[start..(start + len)])
    }
}

/// A trait for token sources that provide tokens for the [`Readable`] and [`DynReadable`]
/// traits and the [`input!`] macro.
pub trait Source<R: Read> {
    /// Creates a new token source.
    fn new(source: R) -> Self;

    /// Returns the next token.
    fn next_token(&mut self) -> Option<&[u8]>;

    /// Returns the next line.
    ///
    /// If there are still tokens in the current line, that line will be returned.
    fn next_line(&mut self) -> Option<&[u8]>;

    /// Returns `true` if there's no token left to read.
    fn is_empty(&mut self) -> bool;
}

pub(crate) fn next_token_unwrap<R: Read, S: Source<R>>(source: &mut S) -> &[u8] {
    source.next_token().expect("failed to get token")
}

/// A token source that reads the entire input at once.
///
/// Use for normal competitive programming input. Reads everything up front; fastest.
/// For interactive problems, use [`LineSource`] instead, which reads input line by line.
pub struct FullSource<R: Read> {
    tokens: Tokens,
    _r: PhantomData<R>,
}

impl<R: Read> Source<R> for FullSource<R> {
    fn new(mut source: R) -> Self {
        let mut data = Vec::new();
        source.read_to_end(&mut data).expect("failed to read input");
        Self {
            tokens: Tokens::new(data),
            _r: PhantomData,
        }
    }

    fn next_token(&mut self) -> Option<&[u8]> {
        self.tokens.next_token()
    }

    fn next_line(&mut self) -> Option<&[u8]> {
        self.tokens.next_line()
    }

    fn is_empty(&mut self) -> bool {
        self.tokens.is_empty()
    }
}

/// A token source that read input line by line.
///
/// Use for interactive problems, where input arrives line by line depending on
/// previous output. For normal problems, prefer [`FullSource`], which reads all
/// input at once, which is faster.
pub struct LineSource<R: Read> {
    tokens: Tokens,
    lines: Split<BufReader<R>>,
}

impl<R: Read> LineSource<R> {
    fn refill(&mut self) -> Option<()> {
        while self.tokens.is_empty() {
            let line = self.lines.next()?.expect("failed to read input");
            self.tokens = Tokens::new(line);
        }
        Some(())
    }
}

impl<R: Read> Source<R> for LineSource<R> {
    fn new(source: R) -> Self {
        Self {
            tokens: Tokens::new(Vec::new()),
            lines: BufReader::new(source).split(b'\n'),
        }
    }

    fn next_token(&mut self) -> Option<&[u8]> {
        self.refill()?;
        self.tokens.next_token()
    }

    fn next_line(&mut self) -> Option<&[u8]> {
        self.refill()?;
        self.tokens.cursor = self.tokens.data.len();
        Some(&self.tokens.data)
    }

    fn is_empty(&mut self) -> bool {
        self.refill().is_none()
    }
}

/// A type alias that's [`LineSource`] for debug builds and [`FullSource`] for
/// release builds.
///
/// It's more convenient to input line by line when testing locally, where input
/// arrives as you hit Enter. Since online judges usually compile with `--release`,
/// it will use the fast [`FullSource`] when run on there.
#[cfg(debug_assertions)]
pub type AutoSource<R> = LineSource<R>;
#[cfg(not(debug_assertions))]
pub type AutoSource<R> = FullSource<R>;

/// Reads values from a token source into variables.
///
/// # Syntax
///
/// ```ignore
/// input! {
///     [mut] x: T,  // for `Readable` types
///     [mut] dyn y: config,  // for `DynReadable` types
///     /* ... */
/// }
/// ```
/// - `dyn` (optional): Uses [`DynReadable`] instead of [`Readable`], enabling
///   reading using runtime configurations.
/// - `mut` (optional): Makes the variable mutable. If not presented, the variable
///   will be immutable, matching Rust `let` and `let mut`.
///
/// # Examples
///
/// ```
/// use std::io::Cursor;
/// use cpproio::{arr, input, Source, LineSource};
///
/// let cursor = Cursor::new("\r\n  3 5\n1   4  7\n0  2 3 6 8   ");
/// let mut source = LineSource::new(cursor);
///
/// input! {
///     &mut source,
///     n: usize,
///     m: usize,
///     dyn a: arr!(i64; n),
///     dyn b: arr!(i64; m),
/// }
///
/// let mut i = 0;
/// let mut j = 0;
/// let mut c = Vec::with_capacity(n + m);
///
/// while i < n && j < m {
///     if a[i] < b[j] {
///         c.push(a[i]);
///         i += 1;
///     } else {
///         c.push(b[j]);
///         j += 1;
///     }
/// }
///
/// while i < n {
///     c.push(a[i]);
///     i += 1;
/// }
/// while j < m {
///     c.push(b[j]);
///     j += 1;
/// }
///
/// assert_eq!(c, vec![0, 1, 2, 3, 4, 6, 7, 8]);
/// ```
#[macro_export]
macro_rules! input {
    ($src:expr $(,)?) => {};
    ($src:expr, $var:ident: $ty:ty $(, $($rest:tt)*)?) => {
        let $var = <$ty as cpproio::Readable>::read($src);
        $crate::input!($src, $($($rest)*)?);
    };
    ($src:expr, mut $var:ident: $ty:ty $(, $($rest:tt)*)?) => {
        let mut $var = <$ty as cpproio::Readable>::read($src);
        $crate::input!($src, $($($rest)*)?);
    };
    ($src:expr, dyn $var:ident: $val:expr $(, $($rest:tt)*)?) => {
        let $var = cpproio::DynReadable::read(&$val, $src);
        $crate::input!($src, $($($rest)*)?);
    };
    ($src:expr, mut dyn $var:ident: $val:expr $(, $($rest:tt)*)?) => {
        let mut $var = cpproio::DynReadable::read(&$val, $src);
        $crate::input!($src, $($($rest)*)?);
    };
    ($($bad:tt)*) => {
        compile_error!("invalid syntax for `input!`")
    }
}
