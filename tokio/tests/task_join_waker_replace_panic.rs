#![warn(rust_2018_idioms)]
#![cfg(feature = "rt")]
#![cfg(panic = "unwind")]

use std::future::Future;
use std::panic::{self, AssertUnwindSafe};
use std::pin::Pin;
use std::sync::Arc;
use std::task::{Context, Wake, Waker};

/// A waker that panics when its last clone is dropped.
struct PanicsOnDrop;

impl Wake for PanicsOnDrop {
    fn wake(self: Arc<Self>) {}
}

impl Drop for PanicsOnDrop {
    fn drop(&mut self) {
        panic!("replaced join waker panics on drop");
    }
}

struct Noop;

impl Wake for Noop {
    fn wake(self: Arc<Self>) {}
}

#[test]
fn join_handle_drops_replacement_waker_when_old_waker_panics() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();

    // The task has not run yet.
    let mut join = rt.spawn(std::future::pending::<()>());

    let first = Waker::from(Arc::new(PanicsOnDrop));
    let poll = Pin::new(&mut join).poll(&mut Context::from_waker(&first));
    assert!(poll.is_pending());
    drop(first);

    // Polling with another waker replaces the first one, whose drop panics.
    let tracker = Arc::new(Noop);
    let second = Waker::from(tracker.clone());
    let res = panic::catch_unwind(AssertUnwindSafe(|| {
        let _ = Pin::new(&mut join).poll(&mut Context::from_waker(&second));
    }));
    assert!(res.is_err());
    drop(second);

    // The JoinHandle must still drop the waker it stored, even though the
    // replacement panicked.
    drop(join);
    assert_eq!(
        Arc::strong_count(&tracker) - 1,
        0,
        "the JoinHandle leaked the replaced waker"
    );

    drop(rt);
}
