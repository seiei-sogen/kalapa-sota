use std::path::Path;

use super::GitCommandError;
use super::run_git_command_returning_stdout_bytes::run_git_command_returning_stdout_bytes;

pub fn run_git_command(
    repository_path: &Path,
    arguments: &[&str],
) -> Result<String, GitCommandError> {
    run_git_command_returning_stdout_bytes(repository_path, arguments, None)
        .map(|stdout| String::from_utf8_lossy(&stdout).into_owned())
}
