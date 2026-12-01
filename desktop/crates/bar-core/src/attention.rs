use bar_threads::ThreadStatus;
use std::collections::HashMap;

#[derive(Debug, PartialEq, Eq)]
pub struct AttentionAlert {
    pub thread_id: String,
    pub body: String,
    pub status: ThreadStatus,
}
impl AttentionAlert {
    pub fn title(&self) -> &'static str {
        match self.status {
            ThreadStatus::Approval => "Approval needed",
            ThreadStatus::Input => "Input needed",
            ThreadStatus::Request => "Guest request",
            ThreadStatus::Limited => "Usage limit reached",
            ThreadStatus::Failed => "Failed needed",
            ThreadStatus::Done => "Task completed",
            _ => "Attention needed",
        }
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AttentionTracker {
    known: Option<HashMap<String, ThreadStatus>>,
}
impl AttentionTracker {
    pub fn update<'a>(
        &mut self,
        threads: impl IntoIterator<Item = (&'a str, &'a str, ThreadStatus)>,
        muted: bool,
    ) -> Vec<AttentionAlert> {
        let threads: Vec<_> = threads.into_iter().collect();
        let current = threads
            .iter()
            .map(|(id, _, status)| (id.to_string(), *status))
            .collect();
        let previous = self.known.replace(current);
        let Some(previous) = previous.filter(|_| !muted) else {
            return vec![];
        };
        threads
            .into_iter()
            .filter_map(|(id, title, status)| {
                let prev = previous.get(id).copied();
                let completed = status == ThreadStatus::Done
                    && matches!(prev, Some(ThreadStatus::Working | ThreadStatus::Goal));
                let needs_alert = matches!(
                    status,
                    ThreadStatus::Approval
                        | ThreadStatus::Input
                        | ThreadStatus::Request
                        | ThreadStatus::Failed
                        | ThreadStatus::Limited
                );
                ((completed || (needs_alert && prev != Some(status)))).then(|| AttentionAlert {
                    thread_id: id.into(),
                    body: title.into(),
                    status,
                })
            })
            .collect()
    }
}
