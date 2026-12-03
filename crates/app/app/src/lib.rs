//! Crate for managing global app state. Integrates all crates within the super app folder into one simpler API

use std::time::Duration;

use anyhow::anyhow;
use app_context::{AppContext, AppMode};
use app_message::AppMessageManager;
use crossterm::event::{self, Event};
use ratatui::{DefaultTerminal, Frame};
use task::TaskId;
use task_supervisor::TaskSupervisor;

/// Global App state and management
pub struct App<'a> {
    pub mode: AppMode,
    pub should_run: bool,

    task_supervisor: TaskSupervisor,
    message_manager: AppMessageManager,
    terminal: &'a mut DefaultTerminal,
}

impl<'a> App<'a> {
    pub fn new(terminal: &'a mut DefaultTerminal) -> Self {
        Self {
            mode: AppMode::Challenge,
            should_run: true,
            task_supervisor: TaskSupervisor::new(),
            message_manager: AppMessageManager::new(),
            terminal,
        }
    }
}

impl App<'_> {
    pub fn events(&self) -> anyhow::Result<Option<Event>> {
        if event::poll(Duration::from_millis(20))? {
            Ok(Some(event::read()?))
        } else {
            Ok(None)
        }
    }

    pub fn draw(
        &mut self,
        render: impl FnOnce(&mut Frame<'_>) -> anyhow::Result<()>,
    ) -> anyhow::Result<()> {
        self.terminal
            .try_draw(|frame| render(frame).map_err(std::io::Error::other))?;
        Ok(())
    }

    pub fn context(&self) -> AppContext {
        AppContext {
            msg_sender: self.message_manager.sender(),
            mode: self.mode.clone(),
        }
    }

    pub fn spawn_task<F, Fut>(&mut self, f: F) -> TaskId
    where
        F: FnOnce(AppContext) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        self.task_supervisor.new_task(&self.context(), f)
    }

    pub fn spawn_blocking_task<F>(&mut self, f: F) -> TaskId
    where
        F: FnOnce(AppContext) -> () + Send + 'static,
    {
        self.task_supervisor.new_blocking_task(&self.context(), f)
    }
}
