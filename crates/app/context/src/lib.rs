use app_message::AppMessage;
use crossbeam_channel::Sender;

#[derive(Debug, Clone, Default)]
pub enum AppMode {
    /// read-only mode for PR reviews, codebase summaries, and identifying patterns
    Review,

    /// editable mode; high-precision and must have every edit reviewed and approved by the developer
    Write,

    /// can only create and edit markdown for writing rich plans that cna be used by the developer or other agents
    /// (including clever ducky)
    /// developer can choose to restrict which files by default README.md will be restricted from editing
    Plan,

    /// Combative read-only mode for aggressive planning, research, and peer-programming. Encourages developers to find
    /// good tools
    ///
    /// Might be considered a bad agent by some but my goal is for an agent that is a tool and not a stooge
    #[default]
    Challenge,
}

/// Read-only snapshot of App
#[derive(Clone)]
pub struct AppContext {
    pub msg_sender: Sender<AppMessage>,
    pub mode: AppMode,
}
