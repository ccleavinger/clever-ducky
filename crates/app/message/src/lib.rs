use app_error::AppError;
use crossbeam_channel::{Receiver, Sender, unbounded};
use task::{Progress, TaskId, TaskPurpose, TaskResult};

pub enum AppMessage {
    TaskStarted {
        task_id: TaskId,
        purpose: TaskPurpose,
    },
    Progress {
        task_id: TaskId,
        update: Progress,
    },
    Completed {
        task_id: TaskId,
        result: TaskResult,
    },
    Failed {
        task_id: TaskId,
        err: AppError,
    },
}

pub struct AppMessageManager {
    pub tx: Sender<AppMessage>,
    rx: Receiver<AppMessage>,
}

impl AppMessageManager {
    pub fn new() -> Self {
        let (s, r) = unbounded();

        Self { tx: s, rx: r }
    }

    /// Get top messages, up to 64 in a boxed slice
    pub fn messages(&mut self) -> Box<[AppMessage]> {
        let v = self.rx.iter().collect::<Vec<_>>();

        v.into_boxed_slice()
    }

    /// Literally just a clone of the sender
    pub fn sender(&self) -> Sender<AppMessage> {
        self.tx.clone()
    }
}
