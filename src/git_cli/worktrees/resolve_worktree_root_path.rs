use std::ffi::OsString;
use std::os::unix::ffi::OsStringExt;
use std::path::{Path, PathBuf};

use crate::git_cli::GitCommandError;
use crate::git_cli::run_git_command::run_git_command;
use crate::git_cli::run_git_command_returning_stdout_bytes::run_git_command_returning_stdout_bytes;
use crate::repository::WorktreeRootPath;

pub fn resolve_worktree_root_path(path: &Path) -> Result<WorktreeRootPath, GitCommandError> {
    // bare リポジトリでは --show-toplevel が失敗する。--absolute-git-dir なら git worktree list の bare の行と同じパスになる。
    let root_query =
        if run_git_command(path, &["rev-parse", "--is-inside-work-tree"])?.trim() == "true" {
            "--show-toplevel"
        } else {
            "--absolute-git-dir"
        };
    // パスは UTF-8 とは限らないので、文字列にせずバイト列のまま PathBuf にする。
    let mut root_path =
        run_git_command_returning_stdout_bytes(path, &["rev-parse", root_query], None)?;
    if root_path.last() == Some(&b'\n') {
        root_path.pop();
    }
    Ok(WorktreeRootPath(PathBuf::from(OsString::from_vec(
        root_path,
    ))))
}
