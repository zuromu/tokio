#![warn(rust_2018_idioms)]
#![cfg(feature = "full")]
#![cfg(panic = "unwind")]

use std::panic::{self, AssertUnwindSafe};
use std::sync::Arc;

use tokio::runtime::Builder;

struct PayloadPanicsOnDrop;

impl Drop for PayloadPanicsOnDrop {
    fn drop(&mut self) {
        panic!("the panic payload panics on drop");
    }
}

struct OutputPanicsOnDrop;

impl Drop for OutputPanicsOnDrop {
    fn drop(&mut self) {
        panic::panic_any(PayloadPanicsOnDrop);
    }
}

// The runtime's handle owns the `on_thread_start` closure, and every task
// holds the handle. The marker's strong count therefore tells whether a task
// is still alive after the runtime is dropped.
fn runtime_with_marker() -> (tokio::runtime::Runtime, Arc<()>) {
    let marker = Arc::new(());
    let m = marker.clone();
    let rt = Builder::new_current_thread()
        .on_thread_start(move || {
            let _ = &m;
        })
        .build()
        .unwrap();
    (rt, marker)
}

#[test]
fn output_panic_payload_drop_in_complete() {
    let (rt, marker) = runtime_with_marker();

    // With the `JoinHandle` gone, the task drops its output when it completes.
    drop(rt.spawn(async { OutputPanicsOnDrop }));
    let ran = panic::catch_unwind(AssertUnwindSafe(|| {
        rt.block_on(tokio::task::yield_now());
    }));
    drop(rt);

    assert!(ran.is_ok(), "the payload's panic left block_on");
    assert_eq!(
        Arc::strong_count(&marker),
        1,
        "the task was not freed after its output's panic payload panicked"
    );
}

#[test]
fn output_panic_payload_drop_in_join_handle() {
    let (rt, marker) = runtime_with_marker();

    // Let the task complete with its output stored, then drop the join handle
    // without reading the output.
    let handle = rt.spawn(async { OutputPanicsOnDrop });
    rt.block_on(tokio::task::yield_now());
    let dropped = panic::catch_unwind(AssertUnwindSafe(|| drop(handle)));
    drop(rt);

    assert!(dropped.is_ok(), "the payload's panic left JoinHandle::drop");
    assert_eq!(
        Arc::strong_count(&marker),
        1,
        "the task was not freed after its output's panic payload panicked"
    );
}
