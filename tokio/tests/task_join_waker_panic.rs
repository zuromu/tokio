#![warn(rust_2018_idioms)]

use std::future::Future;
use std::panic::{self, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Wake, Waker};

use tokio::task::AbortHandle;

/// A waker that panics when its last clone is dropped.
struct PanicsOnDrop;

impl Wake for PanicsOnDrop {
    fn wake(self: Arc<Self>) {}
}

impl Drop for PanicsOnDrop {
    fn drop(&mut self) {
        panic!("join waker panics on drop");
    }
}

/// A waker that panics both when woken and when its last clone is dropped.
struct PanicsOnWakeAndDrop {
    _abort: AbortHandle,
}

impl Wake for PanicsOnWakeAndDrop {
    fn wake(self: Arc<Self>) {
        panic!("join waker panics on wake");
    }

    fn wake_by_ref(self: &Arc<Self>) {
        panic!("join waker panics on wake");
    }
}

impl Drop for PanicsOnWakeAndDrop {
    fn drop(&mut self) {
        panic!("join waker panics on drop");
    }
}

/// A waker that panics when woken and keeps the task alive through its abort
/// handle.
struct PanicsOnWake {
    _abort: AbortHandle,
}

impl Wake for PanicsOnWake {
    fn wake(self: Arc<Self>) {
        panic!("join waker panics on wake");
    }

    fn wake_by_ref(self: &Arc<Self>) {
        panic!("join waker panics on wake");
    }
}

fn runtime(marker: &Arc<()>) -> tokio::runtime::Runtime {
    let m = marker.clone();
    tokio::runtime::Builder::new_current_thread()
        .on_thread_start(move || {
            let _ = &m;
        })
        .build()
        .unwrap()
}

/// Runs the runtime until the task behind `join` has completed.
fn run_until_finished(rt: &tokio::runtime::Runtime, join: &mut tokio::task::JoinHandle<()>) {
    while !join.is_finished() {
        rt.block_on(tokio::task::yield_now());
    }
}

#[test]
fn join_waker_panics_on_drop() {
    let marker = Arc::new(());
    let rt = runtime(&marker);
    let mut join = rt.spawn(std::future::pending::<()>());

    let waker = Waker::from(Arc::new(PanicsOnDrop));
    let _ = Pin::new(&mut join).poll(&mut Context::from_waker(&waker));
    // The `JoinHandle` now holds the waker's last clone.
    drop(waker);

    let dropped = panic::catch_unwind(AssertUnwindSafe(move || drop(join)));
    drop(rt);

    assert!(
        dropped.is_ok(),
        "JoinHandle::drop should swallow a panic from the waker's destructor"
    );
    assert_eq!(
        Arc::strong_count(&marker),
        1,
        "the task should not outlive the runtime"
    );
}

#[test]
fn join_waker_panics_on_drop_after_completion() {
    let marker = Arc::new(());
    let rt = runtime(&marker);
    let mut join = rt.spawn(async {});

    let waker = Waker::from(Arc::new(PanicsOnDrop));
    let _ = Pin::new(&mut join).poll(&mut Context::from_waker(&waker));
    drop(waker);

    run_until_finished(&rt, &mut join);

    let dropped = panic::catch_unwind(AssertUnwindSafe(move || drop(join)));
    drop(rt);

    assert!(
        dropped.is_ok(),
        "JoinHandle::drop should swallow a panic from the waker's destructor"
    );
    assert_eq!(
        Arc::strong_count(&marker),
        1,
        "the task should not outlive the runtime"
    );
}

#[test]
fn join_waker_panics_on_wake() {
    let marker = Arc::new(());
    let rt = runtime(&marker);
    let mut join = rt.spawn(async {});

    let state = Arc::new(PanicsOnWake {
        _abort: join.abort_handle(),
    });
    let waker = Waker::from(state.clone());
    let _ = Pin::new(&mut join).poll(&mut Context::from_waker(&waker));
    drop(waker);

    // The task completes and wakes the join waker, which panics. The task
    // system catches that panic.
    run_until_finished(&rt, &mut join);
    rt.block_on(&mut join).unwrap();
    drop(join);

    assert!(
        Arc::strong_count(&state) == 1,
        "JoinHandle::drop should drop its waker even if the waker panicked on wake"
    );

    drop(state);
    drop(rt);

    assert_eq!(
        Arc::strong_count(&marker),
        1,
        "the task should not outlive the runtime"
    );
}

#[test]
fn join_waker_panics_on_wake_and_drop() {
    let marker = Arc::new(());
    let rt = runtime(&marker);
    let mut join = rt.spawn(async {});

    let state = Arc::new(PanicsOnWakeAndDrop {
        _abort: join.abort_handle(),
    });
    let waker = Waker::from(state.clone());
    let _ = Pin::new(&mut join).poll(&mut Context::from_waker(&waker));
    drop(waker);

    run_until_finished(&rt, &mut join);
    rt.block_on(&mut join).unwrap();

    let dropped = panic::catch_unwind(AssertUnwindSafe(move || drop(join)));
    assert!(
        dropped.is_ok(),
        "JoinHandle::drop should swallow a panic from the waker's destructor"
    );
    assert!(
        Arc::strong_count(&state) == 1,
        "JoinHandle::drop should drop its waker"
    );

    // Dropping the last clone of this waker panics by design.
    let state_dropped = panic::catch_unwind(AssertUnwindSafe(move || drop(state)));
    assert!(state_dropped.is_err());

    drop(rt);

    assert_eq!(
        Arc::strong_count(&marker),
        1,
        "the task should not outlive the runtime"
    );
}
