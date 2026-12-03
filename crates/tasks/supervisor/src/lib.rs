//! Task supervisor library that defines traits and key features for clever ducky's underlying async operations
//! `Default` task supervisor is a simplistic wrapper around tokio

use app_context::AppContext;
use std::{
    collections::{HashMap, hash_map::Entry},
    future::Future,
};
use task::{TaskId, get_task_id};
use tokio::{runtime::Handle, task::JoinHandle};

pub struct TaskSupervisor {
    jobs: HashMap<TaskId, JoinHandle<()>>,
    rt_handle: Handle,
}

impl TaskSupervisor {
    pub fn new() -> Self {
        Self {
            rt_handle: Handle::current(),
            jobs: HashMap::new(),
        }
    }

    pub fn new_task<F, Fut>(&mut self, ctx: &AppContext, f: F) -> TaskId
    where
        F: FnOnce(AppContext) -> Fut + Send + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        let ctx = ctx.clone();
        let id = get_task_id();

        let handle = self.rt_handle.spawn(async move {
            f(ctx).await;
        });

        self.jobs.insert(id, handle);

        id
    }

    pub fn new_blocking_task<F>(&mut self, ctx: &AppContext, f: F) -> TaskId
    where
        F: FnOnce(AppContext) -> () + Send + 'static,
    {
        let ctx = ctx.clone();
        let id = get_task_id();

        let handle = self.rt_handle.spawn_blocking(move || {
            f(ctx);
        });

        self.jobs.insert(id, handle);

        id
    }

    pub fn cancel_task(&mut self, id: TaskId) {
        if let Entry::Occupied(o) = self.jobs.entry(id) {
            let handle = o.get();

            handle.abort();
        }
        // TODO: handle or report the alternative case
    }

    pub fn cancel_and_remove_task(&mut self, id: TaskId) {
        if let Entry::Occupied(o) = self.jobs.entry(id) {
            let handle = o.remove();

            handle.abort();
        }
        // TODO: handle or report the alternative case
    }

    /// remove jobs that are no longer running
    pub fn cleanup(&mut self) -> Box<[TaskId]> {
        let ids = self
            .jobs
            .iter()
            .filter(|(_, h)| h.is_finished())
            .map(|(id, _)| id)
            .cloned()
            .collect::<Box<[_]>>();

        for id in &ids {
            self.jobs.remove(id);
        }

        ids
    }
}
