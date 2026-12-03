mod id;
mod progress;
mod purpose;
mod res; // short for result lowk

pub use id::{TaskId, get_task_id};
pub use progress::Progress;
pub use purpose::TaskPurpose;
pub use res::TaskResult;

pub trait Task {}
