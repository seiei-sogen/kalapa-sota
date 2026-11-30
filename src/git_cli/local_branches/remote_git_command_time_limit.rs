use std::time::Duration;

/// push と pull の git をここまでで止める。リモートが応答しないと、Pull と Push がいつまでも押せなくなるので (#28)。
pub const REMOTE_GIT_COMMAND_TIME_LIMIT: Duration = Duration::from_secs(30);
