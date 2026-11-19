
#[derive(Debug)]
pub struct Condition {
    pub v: bool
}

#[derive(Debug)]
pub struct Block {
    start_pc: i32,
    end_pc: i32,  // 结束返回这里。

}