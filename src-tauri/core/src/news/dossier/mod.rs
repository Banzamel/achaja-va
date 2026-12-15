//! Fills the knowledge base of my Jira issues (knowledge/issue): after the board is read, every new
//! or changed issue is read with its comments and files, Slack is searched for it, and a summary is
//! written - a few issues at a time, so the news checks keep their pace. Slack news about an issue
//! join its dossier at once (slack_news.rs). Reading tools only.

mod apply;
mod fetch;
mod prompt;
mod queue;
mod slack_news;
mod sync;

pub use slack_news::{issues_hint, take as take_slack};
pub use sync::run;
