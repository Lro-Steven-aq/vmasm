pub mod control;
pub mod error;
pub mod instruction;
pub mod memory;
pub mod types;
pub mod value;

/// Register one heap type for `NEW <type>`.
///
/// The type must implement [`types::HeapType`].
#[macro_export]
macro_rules! register_type {
    ($ty:ty) => {
        $crate::__private::inventory::submit! {
            $crate::types::TypeRegistration {
                name: <$ty as $crate::types::HeapType>::TYPE_NAME,
                aliases: <$ty as $crate::types::HeapType>::ALIASES,
                factory: |args| {
                    Ok(Box::new(
                        <$ty as $crate::types::HeapType>::from_args(args)?
                    ))
                },
            }
        }
    };
}

/// Register several heap types at once.
#[macro_export]
macro_rules! register_types {
    ($($ty:ty),* $(,)?) => {
        $( $crate::register_type!($ty); )*
    };
}

#[doc(hidden)]
pub mod __private {
    pub use inventory;
}

pub const FALSE: i32 = 0;
pub const TRUE: i32 = 1;
