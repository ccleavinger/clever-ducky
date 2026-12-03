use std::{
    num::NonZeroU64,
    sync::atomic::{AtomicU64, Ordering},
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskId(NonZeroU64); // NonZero to enable tighter enum/Option packing

static NEXT_TASK_ID: AtomicU64 = AtomicU64::new(1);

pub fn get_task_id() -> TaskId {
    let nxt_tsk_id = &NEXT_TASK_ID;

    // NEXT_JOB_ID starts on
    let ret = TaskId(unsafe { NonZeroU64::new_unchecked(nxt_tsk_id.load(Ordering::Relaxed)) });

    let val = nxt_tsk_id.fetch_add(1, Ordering::Relaxed);

    // On overflow wrap to 1 instead to gauruntee JobId is non
    nxt_tsk_id.store(val.max(1), Ordering::Relaxed);

    ret
}
