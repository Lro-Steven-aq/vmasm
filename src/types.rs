use std::fmt::Debug;

use dyn_clone::{DynClone, clone_trait_object};



pub mod string;

#[typetag::serde(tag = "type")]
pub trait Object: Send + Sync + Debug + DynClone + 'static {
    fn type_name(&self) -> &'static str;
}

clone_trait_object!(Object);
