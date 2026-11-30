use std::path::Path;

use super::remote_git_command_time_limit::REMOTE_GIT_COMMAND_TIME_LIMIT;
use crate::git_cli::GitCommandError;
use crate::git_cli::run_git_command_returning_stdout_bytes::run_git_command_returning_stdout_bytes;

pub fn pull_current_branch_fast_forward_only(
    repository_path: &Path,
) -> Result<(), GitCommandError> {
    run_git_command_returning_stdout_bytes(
        repository_path,
        &[
            // 枝分かれしたときに git が足すヒントの 9 行を、赤い帯に出さない。
            "-c",
            "advice.diverging=false",
            // 利用者の merge.autoStash=true だと、未コミットの変更を退避して戻すときに衝突の印を残し、成功で終わる。
            "-c",
            "merge.autoStash=false",
            "pull",
            // 古い git は、pull.rebase=true を --ff-only より優先して rebase を始めてしまう。
            "--no-rebase",
            "--ff-only",
            "--quiet",
        ],
        Some(REMOTE_GIT_COMMAND_TIME_LIMIT),
    )
    .map(|_| ())
}
