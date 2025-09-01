//! Application use-cases expressed as commands.
pub mod command;
pub mod command_result;
pub mod execute;

pub use command::Command;
pub use command_result::CommandResult;
pub use execute::execute;
