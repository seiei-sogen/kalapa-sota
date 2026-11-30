use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

use crate::git_cli::GitCommandError;
use crate::repository::{CommitId, Worktree, WorktreeCheckout, WorktreeRootPath};

// パスは UTF-8 とは限らないので、出力をバイト列のまま読む。
pub fn parse_worktree_list_porcelain(output: &[u8]) -> Result<Vec<Worktree>, GitCommandError> {
    // 属性は NUL で終わり、レコードはもう 1 つの NUL、つまり空の属性で終わる。
    let attributes_of_all_records: Vec<&[u8]> = output.split(|byte| *byte == b'\0').collect();
    attributes_of_all_records
        .split(|attribute| attribute.is_empty())
        .filter(|record| !record.is_empty())
        .map(|record| {
            let unexpected_record = || GitCommandError {
                message: format!(
                    "unexpected git worktree list output: {:?}",
                    record
                        .iter()
                        .map(|attribute| String::from_utf8_lossy(attribute))
                        .collect::<Vec<_>>()
                ),
            };
            let named_attributes: Vec<(&[u8], &[u8])> = record
                .iter()
                .map(|attribute| {
                    attribute
                        .iter()
                        .position(|byte| *byte == b' ')
                        .map_or((*attribute, &[][..]), |space| {
                            (&attribute[..space], &attribute[space + 1..])
                        })
                })
                .collect();
            let [(b"worktree", root_path), other_attributes @ ..] = &named_attributes[..] else {
                return Err(unexpected_record());
            };
            // locked、prunable、知らない属性は、何をチェックアウトしているかに関わらないので読まない。
            let attribute_value = |name: &[u8]| {
                other_attributes
                    .iter()
                    .find(|(attribute_name, _)| *attribute_name == name)
                    .map(|(_, value)| String::from_utf8_lossy(value))
            };
            let checkout = if attribute_value(b"bare").is_some() {
                Some(WorktreeCheckout::Bare)
            } else if attribute_value(b"detached").is_some() {
                attribute_value(b"HEAD").map(|head_commit_id| WorktreeCheckout::DetachedHead {
                    head_commit_id: CommitId(head_commit_id.into_owned()),
                })
            } else {
                // HEAD が壊れたワークツリーは branch も detached も持たない。1 つ壊れただけで、リポジトリ全体を開けなくしない。
                Some(
                    attribute_value(b"branch")
                        .as_deref()
                        .and_then(|branch_refname| branch_refname.strip_prefix("refs/heads/"))
                        .map_or(WorktreeCheckout::UnreadableHead, |branch_name| {
                            WorktreeCheckout::Branch {
                                branch_name: branch_name.to_string(),
                            }
                        }),
                )
            }
            .ok_or_else(unexpected_record)?;
            Ok(Worktree {
                root_path: WorktreeRootPath(PathBuf::from(OsStr::from_bytes(root_path))),
                checkout,
            })
        })
        .collect()
}
