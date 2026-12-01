use std::any::Any;
use std::fmt::Debug;

use super::ParsedRXingResult;

/// Data of any type from a custom parser, for results that none of the built-in types fit.
///
/// Read it back with [`downcast_ref`](Self::downcast_ref).
#[derive(Debug)]
pub struct OtherParsedResult {
    data: Box<dyn DynEq>,
}

impl ParsedRXingResult for OtherParsedResult {
    fn getType(&self) -> super::ParsedRXingResultType {
        super::ParsedRXingResultType::Other
    }

    fn getDisplayRXingResult(&self) -> String {
        format!("{:?}", self.data)
    }
}

/// Equality between values of possibly different types, so [`OtherParsedResult`] can implement
/// `PartialEq`. Implemented for every `PartialEq + Debug + Send + Sync + 'static` type.
pub trait DynEq: Any + Debug + Send + Sync {
    /// Returns `true` if `other` has the same type as `self` and is equal to it.
    fn dyn_eq(&self, other: &dyn Any) -> bool;
}

// Every 'static + Send + Sync type that implements PartialEq gets this for free
impl<T: Any + PartialEq + Debug + Send + Sync> DynEq for T {
    fn dyn_eq(&self, other: &dyn Any) -> bool {
        other.downcast_ref::<T>().is_some_and(|o| self == o)
    }
}

impl OtherParsedResult {
    /// Wraps `data`.
    pub fn new<T: DynEq>(data: T) -> Self {
        Self {
            data: Box::new(data),
        }
    }

    /// Accepts an already-boxed value
    pub fn from_boxed(data: Box<dyn DynEq>) -> Self {
        Self { data }
    }

    /// Returns the wrapped data as `&dyn Any`.
    pub fn get_data(&self) -> &dyn Any {
        &*self.data // upcast dyn DynEq -> dyn Any (Rust 1.86+)
    }

    /// Returns the wrapped data as a `T`, or `None` if it is another type.
    pub fn downcast_ref<T: Any>(&self) -> Option<&T> {
        self.get_data().downcast_ref::<T>()
    }
}

impl PartialEq for OtherParsedResult {
    fn eq(&self, other: &Self) -> bool {
        self.data.dyn_eq(&*other.data)
    }
}

impl Eq for OtherParsedResult {}
