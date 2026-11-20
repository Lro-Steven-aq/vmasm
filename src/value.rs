// use std::{any::Any, fmt::Debug};

use log::error;


pub type Value = i32;

pub fn from_str(value: &str) -> Value {
    if value == "" {
        return 0;
    }
    match value.parse::<Value>() {
        Ok(v) => v,
        Err(e) => {error!("Parse Error: {e}"); 0},
    }
}

// #[derive(Debug)]
// pub struct Value {
//     val: Option<Box<dyn Any>>,
//     typ: Type
// }
// impl Value {
//     fn is_null(&self) -> bool {
//         if let Some(_) = self.val {
//             false
//         } else {
//             true
//         }
//     }
//     fn is_true(&mut self) -> bool {
//         if self.is_null() {
//             return false;
//         }
//         let val: Box<dyn Any + 'static> = &self.val.unwrap();
//         match self.typ {
//             Type::Intager => {
//                 let v = match val.downcast_mut::<i32>() {
//                     Some(v) => v.clone(),
//                     None => return false,
//                 };
//                 if v == 0 {
//                     return false;
//                 }
//                 return true;
//             }
//             Type::Boolean => {
//                 match val.downcast_mut::<bool>() {
//                     Some(v) => {
//                         if !v.clone() {
//                             return true;
//                         } else {
//                             return true;
//                         }
//                     },
//                     None => false,
//                 }
//             }
//             Type::Character => {
//                 return true;
//             }
//         }
//     }
//     fn is_false(&self) -> bool {
//         !self.is_true()
//     }
//     fn to_string(&self) -> &str;
//     fn println(&self);
//     fn get_type(&self) -> Type {
//         self.typ
//     }

//     fn try_to_int(&self) -> Option<i32>;
//     fn try_to_float(&self) -> Option<f32> {
//         unimplemented!()
//     }
// }

// pub enum Type {
//     Intager,
//     // Float,
//     // String,
//     Character,
//     Boolean,
// }
