use crate::IntKin;

/// Adapts a nightly field's const trait method to the inherent `try_make`
/// signature of a stable field. Dispatch is entirely by type projection.
pub struct FieldReader<T>(core::marker::PhantomData<T>);

impl<T: IntKin + Copy> FieldReader<T> {
    /// ref: ./xscript/hot_try_make/README.md
    #[inline(always)]
    pub const fn try_make(value: T::Raw) -> Result<T, T::Raw>
    where
        T: [const] IntKin,
    {
        return match T::read(value) {
            Some(value) => Ok(value),
            None => Err(value),
        };
    }
}
