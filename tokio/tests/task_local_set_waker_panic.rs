#![warn(rust_2018_idioms)]
#![cfg(feature = "full")]
#![cfg(panic = "unwind")]

use std::cell::RefCell;
use std::future::Future;
use std::panic::{self, AssertUnwindSafe};
use std::pin::Pin;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};

use tokio::task::LocalSet;

struct PanicsOnWake;

impl Wake for PanicsOnWake {
    fn wake(self: Arc<Self>) {
        panic!("LocalSet waker panics on wake");
    }
}

/// Waker that records when it is dropped, i.e. when the `LocalSet` state that
/// stores it is freed.
struct Tracked {
    dropped: Arc<AtomicBool>,
}

impl Wake for Tracked {
    fn wake(self: Arc<Self>) {}
}

impl Drop for Tracked {
    fn drop(&mut self) {
        self.dropped.store(true, Ordering::SeqCst);
    }
}

/// Waking a task of an idle `LocalSet` by value schedules it through the
/// `LocalSet`'s own waker. If that waker panics, the panic must still reach the
/// caller, but the reference to the task has to be released on the way out.
/// Otherwise the task is never freed, and neither is the `LocalSet` state it
/// points at.
#[test]
fn wake_by_val_does_not_leak_when_lset_waker_panics() {
    let rt = tokio::runtime::Builder::new_current_thread()
        .build()
        .unwrap();
    let _enter = rt.enter();

    let mut local = LocalSet::new();
    let slot = Rc::new(RefCell::new(None::<Waker>));
    let task_slot = slot.clone();
    local.spawn_local(std::future::poll_fn(move |cx| {
        *task_slot.borrow_mut() = Some(cx.waker().clone());
        Poll::<()>::Pending
    }));

    // Run the task once, polling the LocalSet with a waker that panics on wake.
    let waker = Waker::from(Arc::new(PanicsOnWake));
    let _ = Pin::new(&mut local).poll(&mut Context::from_waker(&waker));

    // Waking the task by value notifies the LocalSet, whose waker panics.
    let task_waker = slot.borrow_mut().take().unwrap();
    let res = panic::catch_unwind(AssertUnwindSafe(move || task_waker.wake()));
    assert!(res.is_err(), "the LocalSet waker should have panicked");

    // Poll once more with a waker we can observe, then drop everything.
    let dropped = Arc::new(AtomicBool::new(false));
    let tracker = Arc::new(Tracked {
        dropped: dropped.clone(),
    });
    let waker = Waker::from(tracker.clone());
    let _ = Pin::new(&mut local).poll(&mut Context::from_waker(&waker));
    drop(waker);
    drop(slot.borrow_mut().take());
    drop(local);
    drop(tracker);

    assert!(
        dropped.load(Ordering::SeqCst),
        "the LocalSet state outlived the LocalSet after its waker panicked"
    );
}
