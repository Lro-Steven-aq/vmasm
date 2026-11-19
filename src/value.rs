use std::fmt::Debug;




pub trait Value: Debug {
    fn is_null(&self) -> bool;
    fn is_true(&self) -> bool;
    fn is_false(&self) -> bool {
        !self.is_true()
    }
    fn to_string(&self) -> &str;
    fn println(&self);
    fn get_type(&self) -> Type;

    fn try_to_int(&self) -> Option<i32>;
    fn try_to_float(&self) -> Option<f32>;
}

pub enum Type {
    Intager,
    Float,
    String
}
