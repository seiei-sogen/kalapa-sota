use std::io::Read;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use super::GitCommandError;
use super::wait_for_git_process_or_stop_it_at_time_limit::wait_for_git_process_or_stop_it_at_time_limit;

pub fn run_git_command_returning_stdout_bytes(
    repository_path: &Path,
    arguments: &[&str],
    time_limit: Option<Duration>,
) -> Result<Vec<u8>, GitCommandError> {
    let mut command = Command::new("git");
    command
        // 認証を端末で尋ねられても GUI からは答えられず、git が待ち続けてしまう。
        .env("GIT_TERMINAL_PROMPT", "0")
        .arg("-C")
        .arg(repository_path)
        .args(arguments)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    // ssh は GIT_TERMINAL_PROMPT を見ずに端末を直接開いて host key やパスフレーズを尋ねるので、端末から切り離して失敗させる。
    // setsid で git がプロセスグループの先頭になるので、時間切れのときに子プロセスごと止められる。
    // SAFETY: fork と exec の間で呼ぶのは async-signal-safe な setsid だけ。
    unsafe {
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let could_not_run_git = |error: std::io::Error| GitCommandError {
        message: format!("could not run git: {error}"),
    };
    let mut git_process = command.spawn().map_err(could_not_run_git)?;
    // 待つ間にパイプが詰まって git が止まらないよう、標準出力と標準エラーは別のスレッドで読み切る。
    let read_pipe_to_end_in_thread = |mut pipe: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut bytes = Vec::new();
            pipe.read_to_end(&mut bytes).map(|_| bytes)
        })
    };
    let stdout_reader = read_pipe_to_end_in_thread(Box::new(git_process.stdout.take().unwrap()));
    let stderr_reader = read_pipe_to_end_in_thread(Box::new(git_process.stderr.take().unwrap()));
    let exit_status = wait_for_git_process_or_stop_it_at_time_limit(&mut git_process, time_limit);
    let stdout = stdout_reader.join().unwrap().map_err(could_not_run_git)?;
    let stderr = stderr_reader.join().unwrap().map_err(could_not_run_git)?;
    let stderr = String::from_utf8_lossy(&stderr).trim().to_string();
    // 時間切れでも、それまでに git が書いた理由 (ssh の接続失敗など) を赤い帯に残す。
    let exit_status = exit_status.map_err(|error| GitCommandError {
        message: if stderr.is_empty() {
            error.message
        } else {
            format!("{}: {stderr}", error.message)
        },
    })?;
    if !exit_status.success() {
        // git commit は、コミットするものがないとき status 全体を標準出力に書き、理由はその最後の行に書く。
        let message = if stderr.is_empty() {
            String::from_utf8_lossy(&stdout)
                .lines()
                .rfind(|line| !line.trim().is_empty())
                .unwrap_or_default()
                .trim()
                .to_string()
        } else {
            stderr
        };
        return Err(GitCommandError { message });
    }
    Ok(stdout)
}
