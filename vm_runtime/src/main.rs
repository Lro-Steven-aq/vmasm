
use vm_runtime::command_line::parse_command_line_and_run;

/// The main function.
/// Initialize the env_logger and get commandline arguments
fn main() -> vm_core::error::ResultIgnoringOk {
    env_logger::Builder::from_env(
        env_logger::Env::default()
            .filter("VM_LOG")
            .default_filter_or("debug"),
    )
    .init();
    parse_command_line_and_run()?;
    Ok(())
}
