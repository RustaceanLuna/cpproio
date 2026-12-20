//! Special marker types for reading

use crate::{next_token_unwrap, DynReadable, Readable, Source};
use std::{io::Read, marker::PhantomData};

/// A marker type for reading input as bytes using [`Readable`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Bytes;

impl Readable for Bytes {
    type Output = Vec<u8>;

    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
        next_token_unwrap(source).to_vec()
    }
}

/// A marker type for reading 1-based unsigned integer using [`Readable`].
///
/// An [`usize`] is parsed and automatically subtracted by 1 to be 0-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Usize1;

impl Readable for Usize1 {
    type Output = usize;

    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
        usize::read(source) - 1
    }
}

/// A marker type for reading 1-based signed integer using [`Readable`].
///
/// An [`isize`] is readd and automatically subtracted by 1 to be 0-based.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Isize1;

impl Readable for Isize1 {
    type Output = isize;

    fn read<R: Read, S: Source<R>>(source: &mut S) -> Self::Output {
        isize::read(source) - 1
    }
}

/// A shorthand for `std::marker::PhantomData::<T>`.
///
/// Since [`PhantomData`] implements [`DynReadable`], this macro can be used in
/// places where a [`DynReadable`] value is needed although the type implements
/// [`Readable`] which parses using the type signature.
#[macro_export]
macro_rules! ty {
    ($ty:ty) => {
        std::marker::PhantomData::<$ty>
    };
}

impl<T: Readable> DynReadable for PhantomData<T> {
    type Output = T::Output;

    fn read<R: Read, I: Source<R>>(&self, source: &mut I) -> Self::Output {
        T::read(source)
    }
}

/// A generic wrapper struct for reading repeated values with [`DynReadable`].
///
/// Unlike [`Readable`] for [`[T; N]`], the length can be a runtime value. Unlike
/// [`Readable`] for [`Vec<T>`], the length does not need to be the next token.
///
/// This struct can be nested to parse multidimensional arrays. Since the first
/// field representing the reading configuration so it can be nestable instead of
/// a type, you use it with [`ty!`] as `Arr(ty!(T), n)` or
/// `Arr(Arr(ty!(T), n), m)`.
#[derive(Debug, Clone, Copy)]
pub struct Arr<T>(pub T, pub usize);

impl<T: DynReadable> DynReadable for Arr<T> {
    type Output = Vec<T::Output>;

    fn read<R: Read, I: Source<R>>(&self, source: &mut I) -> Self::Output {
        (0..self.1).map(|_| self.0.read(source)).collect::<Vec<_>>()
    }
}
