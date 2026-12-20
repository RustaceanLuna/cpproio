//! Special marker types for reading

use crate::{DynReadable, Readable, Source, next_token_unwrap};
use std::io::Read;
use std::marker::PhantomData;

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

impl<T: Readable> DynReadable for PhantomData<T> {
    type Output = T::Output;

    fn read<R: Read, S: Source<R>>(&self, source: &mut S) -> Self::Output {
        T::read(source)
    }
}

/// Returns a runtime configuration for arrays and multidimensional arrays to use
/// with [`DynReadable`].
///
/// The configuration will be read into a nested [`Vec`] with dimensions equal to
/// the dimensions passed into this macro from left to right.
///
/// # Syntax
/// ```ignore
/// arr!(T; N, [M, ...])
/// ```
/// - `T`: The inner type, must implements [`Readable`]
/// - `N, [M, ...]`: Dimensions of the array, passed in row-major order.
///
/// # Examples
/// ```
/// use cpproio::{arr, input, FullSource, Source};
/// use std::io::Cursor;
///
/// let mut source = FullSource::new(Cursor::new("2 3\n1 2 3\n 4 5 6"));
/// input! {
///     &mut source,
///     n: usize,
///     m: usize,
///     dyn a: arr!(i32; n, m),
/// }
///
/// assert_eq!(a, vec![vec![1, 2, 3], vec![4, 5, 6]]);
/// ```
#[macro_export]
macro_rules! arr {
    (@tuple) => {
        ()
    };
    (@tuple $val:expr) => {
        ($val, ())
    };
    (@tuple $val:expr, $($rest:expr),*) => {
        ($val, $crate::arr!(@tuple $($rest),*))
    };
    ($ty:ty $(;)?) => { compile_error!("missing array dimensions") };
    ($ty:ty; $($dim:expr),*) => {
        $crate::marker::__array::__Array($crate::arr!(@tuple $($dim),*), std::marker::PhantomData::<$ty>)
    };
    ($($bad:tt)*) => {
        compile_error!("invalid syntax for `arr!`")
    }
}

#[doc(hidden)]
pub mod __array {
    use crate::{DynReadable, Readable};
    use std::io::Read;
    use std::marker::PhantomData;

    #[derive(Clone, Copy)]
    pub struct __Array<T: Readable, D: Copy>(pub D, pub PhantomData<T>);

    impl<T: Readable> DynReadable for __Array<T, ()> {
        type Output = T::Output;

        fn read<R: std::io::prelude::Read, S: crate::Source<R>>(
            &self,
            source: &mut S,
        ) -> Self::Output {
            T::read(source)
        }
    }

    impl<T: Readable, D: Copy> DynReadable for __Array<T, (usize, D)>
    where
        __Array<T, D>: DynReadable,
    {
        type Output = Vec<<__Array<T, D> as DynReadable>::Output>;

        fn read<R: Read, S: crate::Source<R>>(&self, source: &mut S) -> Self::Output {
            (0..self.0.0)
                .map(|_| {
                    <__Array<T, D> as DynReadable>::read(&__Array(self.0.1, PhantomData), source)
                })
                .collect::<Vec<_>>()
        }
    }
}
