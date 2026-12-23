use crate::{Source, next_token_unwrap};
use std::io::Read;

/// A trait for types that can be read with tokens from an [`Source`].
///
/// For types that require runtime configurations to read, use [`DynReadable`]
/// instead.
///
/// # Built-in implementations
/// Implementations are provided for common types in competitive programming,
/// including:
/// - Primitive integer types (both signed and unsigned).
/// - [`f32`] and [`f64`].
/// - [`String`].
/// - [`[T; N]`] with `T` implementing [`Readable`].
/// - [`Vec<T>`] and [`[T]`] with `T` implementing [`Readable`] (reads first token
///   as length then reads `T` for each element).
/// - Tuples up to 12 elements.
/// - Some marker types in [`crate::marker`].
///
/// Additionally, users can implement this trait for their own types.
pub trait Readable {
    /// The type of the read value.
    type Output;

    /// Read the type with tokens from `source`.
    ///
    /// # Panics
    /// This function panics if `source` is exhausted.
    ///
    /// In debug builds (`debug_assertions` enabled), reading with invalid tokens
    /// will panic.
    ///
    /// In release builds, checks may be omitted and reading with invalid tokens
    /// may panic or produce incorrect values.
    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output;
}

macro_rules! impl_readable_int {
    (($int:ty, $uint:ty)) => {
        impl Readable for $int {
            type Output = Self;

            fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
                let mut bytes = next_token_unwrap(source);
                let is_neg = bytes[0] == b'-';
                if bytes[0] == b'+' || bytes[0] == b'-' {
                    bytes = &bytes[1..];
                }

                let mut result = 0;
                for byte in bytes {
                    let digit = byte.wrapping_sub(b'0');
                    debug_assert!(digit < 10, "invalid digit: {:?}", *byte as char);
                    // |$int::MIN| = $int::MAX + 1, so negative accumulation avoids
                    // overflow when parsing $int::MIN
                    result = result * 10 - digit as $int;
                }

                if is_neg { result } else { -result }
            }
        }

        impl Readable for $uint {
            type Output = Self;

            fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
                let mut bytes = next_token_unwrap(source);
                if bytes[0] == b'+' {
                    bytes = &bytes[1..];
                }

                let mut result = 0;
                for byte in bytes {
                    let digit = byte.wrapping_sub(b'0');
                    debug_assert!(digit < 10, "invalid digit: {:?}", *byte as char);
                    result = result * 10 + digit as $uint;
                }

                result
            }
        }
    };
    (($int:ty, $uint:ty), $($rest:tt),*) => {
        impl_readable_int!(($int, $uint));
        impl_readable_int!($($rest),*);
    }
}

impl_readable_int!(
    (i8, u8),
    (i16, u16),
    (i32, u32),
    (i64, u64),
    (i128, u128),
    (isize, usize)
);

macro_rules! impl_readable_std {
    ($ty:ty) => {
        impl Readable for $ty {
            type Output = Self;

            fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
                let token = next_token_unwrap(source);
                std::str::from_utf8(token)
                    .expect("invalid utf8")
                    .parse()
                    .expect(concat!("failed to parse ", stringify!($ty)))
            }
        }
    };
    ($ty:ty, $($rest:tt),*) => {
        impl_readable_std!($ty);
        impl_readable_std!($($rest),*);
    }
}

impl_readable_std!(String, char, f32, f64);

macro_rules! impl_readable_tuple {
    ($first:ident $(, $rest:ident)*) => {
        impl<$first: Readable $(, $rest: Readable)*> Readable for ($first, $($rest,)*) {
            type Output = ($first::Output, $($rest::Output,)*);

            fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
                ($first::read(source), $($rest::read(source),)*)
            }
        }

        impl_readable_tuple!($($rest),*);
    };
    () => {
        impl Readable for () {
            type Output = Self;

            #[allow(unused_variables)]
            fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {}
        }
    };
}

impl_readable_tuple!(T1, T2, T3, T4, T5, T6, T7, T8, T9, T10, T11, T12);

impl<T: Readable> Readable for [T] {
    type Output = Vec<T::Output>;

    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
        let len = usize::read(source);
        (0..len).map(|_| T::read(source)).collect::<Vec<_>>()
    }
}

impl<T: Readable> Readable for Vec<T> {
    type Output = Vec<T::Output>;

    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
        <[T] as Readable>::read(source)
    }
}

impl<T: Readable, const N: usize> Readable for [T; N] {
    type Output = [T::Output; N];

    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
        std::array::from_fn(|_| T::read(source))
    }
}

/// A trait for types that can be read with tokens from an [`Source`] with
/// runtime configurations.
///
/// For types that don't require runtime configurations to read, use [`Readable`]
/// instead.
///
/// # Built-in implementations
/// Implementations are provided for types:
/// - [`std::marker::PhantomData<T>`]
/// - [`crate::marker::Arr`]
///
/// Additionally, users can implement this trait for their own types.
pub trait DynReadable {
    /// The type of the read value
    type Output;

    /// Read the type with tokens from `source` with `self` as the configuration.
    ///
    /// # Panics
    /// This function panics if `source` is exhausted.
    ///
    /// In debug builds (`debug_assertions` enabled), reading with invalid tokens
    /// will panic.
    ///
    /// In release builds, checks may be omitted and reading with invalid tokens
    /// may panic or produce incorrect values.
    fn read<R: Read, S: Source<R>>(&self, source: &mut S) -> Self::Output;
}
