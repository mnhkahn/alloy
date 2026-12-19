//! Follow-up actions for a successful AI commit. Never restage or recommit.
use crate::{
    git::Repository,
    tag::{self, TagError},
};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AfterCommit {
    None,
    Push,
    PushAndTag,
}

#[derive(Debug, PartialEq, Eq)]
pub enum FinishOutcome {
    Completed(String),
    Cancelled(String),
}

impl AfterCommit {
    pub fn parse(value: &str) -> Result<Self, String> {
        match value {
            "" | "commit" => Ok(Self::None),
            "push" => Ok(Self::Push),
            "tag" => Ok(Self::PushAndTag),
            _ => Err("Unknown commit action.".into()),
        }
    }
}

/// Called only after Git has successfully created the commit. Errors describe
/// the completed steps; retrying Push/Tag must never create another commit.
pub fn finish(
    repo: &Repository,
    action: AfterCommit,
    commit: &str,
    push_tag: bool,
) -> Result<String, TagError> {
    match finish_with_cancel(repo, action, commit, push_tag, None)? {
        FinishOutcome::Completed(done) | FinishOutcome::Cancelled(done) => Ok(done),
    }
}

pub fn finish_cancellable(
    repo: &Repository,
    action: AfterCommit,
    commit: &str,
    push_tag: bool,
    cancel: &AtomicBool,
) -> Result<FinishOutcome, TagError> {
    finish_with_cancel(repo, action, commit, push_tag, Some(cancel))
}

fn is_cancelled(cancel: Option<&AtomicBool>) -> bool {
    cancel.is_some_and(|flag| flag.load(Ordering::SeqCst))
}

fn finish_with_cancel(
    repo: &Repository,
    action: AfterCommit,
    commit: &str,
    push_tag: bool,
    cancel: Option<&AtomicBool>,
) -> Result<FinishOutcome, TagError> {
    if action == AfterCommit::None {
        return Ok(FinishOutcome::Completed("Committed staged changes.".into()));
    }
    if is_cancelled(cancel) {
        return Ok(FinishOutcome::Cancelled(
            "已取消推送（本地提交已保留）。".into(),
        ));
    }
    if repo.head_sha().map_err(TagError::Plain)? != commit {
        return Err(TagError::Plain(
            "Commit succeeded, but HEAD changed; automatic Push stopped.".into(),
        ));
    }
    let push_result = match cancel {
        Some(flag) => repo.push_cancellable(flag),
        None => repo.network("push"),
    };
    if let Err(error) = push_result {
        if error == crate::pre_commit::CANCELLED_MESSAGE || is_cancelled(cancel) {
            return Ok(FinishOutcome::Cancelled(
                "已取消推送（本地提交已保留）。".into(),
            ));
        }
        return Err(TagError::Plain(format!(
            "Commit succeeded; Push failed: {error}. The local commit is kept. Retry with Push."
        )));
    }
    if action == AfterCommit::Push {
        return Ok(FinishOutcome::Completed(
            "Committed and pushed staged changes.".into(),
        ));
    }
    if is_cancelled(cancel) {
        return Ok(FinishOutcome::Cancelled(
            "已取消打标签（本地提交与推送已完成）。".into(),
        ));
    }
    let tag_error = |error| {
        TagError::Plain(format!(
            "Commit and Push succeeded; Tag failed: {error}. Retry with Tag."
        ))
    };
    if repo.head_sha().map_err(tag_error)? != commit {
        return Err(tag_error(
            "HEAD changed after Push; no tag was created.".to_string(),
        ));
    }
    let remote = repo.push_remote().map_err(tag_error)?;
    let preview = tag::prepare_for_remote(repo, Some(remote)).map_err(tag_error)?;
    if is_cancelled(cancel) {
        return Ok(FinishOutcome::Cancelled(
            "已取消打标签（本地提交与推送已完成）。".into(),
        ));
    }
    if preview.head != commit {
        return Err(tag_error(
            "HEAD changed while preparing the tag.".to_string(),
        ));
    }
    let version = &preview.versions["s"];
    match tag::create(
        repo,
        version,
        commit,
        push_tag,
        &preview.remote,
        &preview.push_url,
    ) {
        Ok(done) => Ok(FinishOutcome::Completed(format!(
            "Commit and Push succeeded. {done}"
        ))),
        Err(TagError::Plain(error)) => Err(tag_error(error)),
        Err(TagError::PushFailed {
            message,
            version,
            commit,
            remote,
            push_url,
        }) => Err(TagError::PushFailed {
            message: format!("Commit and Push succeeded; {message}"),
            version,
            commit,
            remote,
            push_url,
        }),
    }
}
