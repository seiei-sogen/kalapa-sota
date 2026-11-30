use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

use super::GitCommandError;

/// git が time_limit までに終わらなければ、git のプロセスグループ (setsid で git が先頭) ごと止める。
pub fn wait_for_git_process_or_stop_it_at_time_limit(
    git_process: &mut Child,
    time_limit: Option<Duration>,
) -> Result<ExitStatus, GitCommandError> {
    let could_not_wait_for_git = |error: std::io::Error| GitCommandError {
        message: format!("could not wait for git: {error}"),
    };
    let Some(time_limit) = time_limit else {
        return git_process.wait().map_err(could_not_wait_for_git);
    };
    let deadline = Instant::now() + time_limit;
    loop {
        if let Some(exit_status) = git_process.try_wait().map_err(could_not_wait_for_git)? {
            return Ok(exit_status);
        }
        if Instant::now() >= deadline {
            // まだ回収していないので、git が直前に終わっていてもこの pid はほかのプロセスに使われていない。
            // SAFETY: kill は引数の整数を読むだけで、メモリに触れない。
            unsafe {
                libc::kill(-(git_process.id() as libc::pid_t), libc::SIGKILL);
            }
            git_process.wait().map_err(could_not_wait_for_git)?;
            return Err(GitCommandError {
                message: format!(
                    "git did not finish within {} s, so it was stopped",
                    time_limit.as_secs()
                ),
            });
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
