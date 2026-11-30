use super::run_git_command::run_git_command;
use super::run_git_command_returning_stdout_bytes::run_git_command_returning_stdout_bytes;

#[test]
fn git_runs_without_a_terminal_so_ssh_prompts_fail_instead_of_waiting() {
    let terminal_reachable = run_git_command(
        &std::env::temp_dir(),
        &[
            "-c",
            "alias.can-open-terminal=!(: </dev/tty) 2>/dev/null && echo yes || echo no",
            "can-open-terminal",
        ],
    )
    .unwrap();
    assert_eq!(terminal_reachable.trim(), "no");
}

#[test]
fn a_git_command_running_past_its_time_limit_is_stopped_with_its_child_processes() {
    let started_at = std::time::Instant::now();

    // sleep は git の孫プロセスで、標準出力のパイプを持つ。グループごと止めないと、パイプが閉じずに戻らない。
    let result = run_git_command_returning_stdout_bytes(
        &std::env::temp_dir(),
        &["-c", "alias.hang=!sleep 60", "hang"],
        Some(std::time::Duration::from_secs(1)),
    );

    let error = result.expect_err("a hanging git is stopped at the time limit");
    assert!(
        error.message.contains("did not finish within 1 s"),
        "{}",
        error.message
    );
    assert!(started_at.elapsed() < std::time::Duration::from_secs(10));
}
