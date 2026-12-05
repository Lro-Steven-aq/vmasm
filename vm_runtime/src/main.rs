use std::env;

use vm_runtime::command_line::parse_command_line;

fn main() -> vm_runtime::error::ResultIgnoringOk {
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .filter("VM_LOG")
            .default_filter_or("debug"),
    )
    .init();

    let args = env::args().collect::<Vec<String>>();
    parse_command_line(args)?;
    Ok(())
}
