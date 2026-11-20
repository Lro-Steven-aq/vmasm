fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().filter("VM_LOG").default_filter_or("debug")).init();
    vm::parser::parse("");
}


#[test]
fn test() {
    let content = r#"
        PUSH 9
        CALL PRINTCH
    "#;
    let instructions = vm::parser::parse(content);
    // instructions.iter().for_each(|v| {
    //     println!("{:?}", v);
    // });
    println!("{:?}", instructions);
}