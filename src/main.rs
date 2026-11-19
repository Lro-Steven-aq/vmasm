fn main() {
    env_logger::Builder::from_env(env_logger::Env::default().filter("VM_LOG").default_filter_or("debug")).init();
    println!("Hello, world!");
}
