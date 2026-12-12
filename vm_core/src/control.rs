use serde::{Deserialize, Serialize};

// #[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
// pub struct Block {
//     pub start_pc: usize,
//     pub end_pc: usize, // 结束返回这里。
// }
pub type StartPc = usize;