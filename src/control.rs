use serde::{Deserialize, Serialize};


#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Condition {
    pub v: bool
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    start_pc: i32,
    end_pc: i32,  // 结束返回这里。

}