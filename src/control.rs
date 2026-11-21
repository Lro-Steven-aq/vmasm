use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    pub v: bool
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub start_pc: usize,
    pub end_pc: usize,  // 结束返回这里。

}