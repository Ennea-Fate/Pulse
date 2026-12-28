//! One desktop session per process. Never wait for network I/O in a window callback.
use std::{
    sync::{Condvar, LazyLock, Mutex},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

#[derive(Default)]
struct Group {
    stopped: Mutex<bool>,
    wake: Condvar,
    handles: Mutex<Vec<JoinHandle<()>>>,
}

impl Group {
    fn stop(&self) {
        *self.stopped.lock().unwrap() = true;
        self.wake.notify_all();
    }

    fn wait(&self, duration: Duration) -> bool {
        let (stopped, _) = self
            .wake
            .wait_timeout_while(self.stopped.lock().unwrap(), duration, |s| !*s)
            .unwrap();
        *stopped
    }

    fn spawn(&self, name: &str, task: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
        let mut handles = self.handles.lock().unwrap();
        if *self.stopped.lock().unwrap() {
            return Err(std::io::ErrorKind::Interrupted.into());
        }
        handles.retain(|h| !h.is_finished());
        handles.push(thread::Builder::new().name(name.to_owned()).spawn(task)?);
        Ok(())
    }

    fn finish(&self, limit: Duration) -> usize {
        self.stop();
        let start = Instant::now();
        let mut handles = std::mem::take(&mut *self.handles.lock().unwrap());
        // A blocking OS call cannot be cancelled by a condition variable.
        // Leave those handles to process exit after a single shared deadline.
        loop {
            handles.retain(|h| !h.is_finished());
            if handles.is_empty() || start.elapsed() >= limit {
                return handles.len();
            }
            thread::sleep(Duration::from_millis(5));
        }
    }
}

static GROUP: LazyLock<Group> = LazyLock::new(Group::default);

pub fn spawn(name: &str, task: impl FnOnce() + Send + 'static) -> std::io::Result<()> {
    GROUP.spawn(name, task)
}
pub fn stopping() -> bool {
    *GROUP.stopped.lock().unwrap()
}
pub fn wait(duration: Duration) -> bool {
    GROUP.wait(duration)
}
pub fn stop() {
    GROUP.stop()
}
pub fn finish() {
    GROUP.finish(Duration::from_millis(800));
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{mpsc, Arc};

    #[test]
    fn stop_wakes_all_waiters_and_prevents_restart() {
        let group = Arc::new(Group::default());
        let (tx, rx) = mpsc::channel();
        for _ in 0..3 {
            let g = group.clone();
            let tx = tx.clone();
            group
                .spawn("sleeper", move || {
                    tx.send(g.wait(Duration::from_secs(600))).unwrap()
                })
                .unwrap();
        }
        group.stop();
        group.stop();
        for _ in 0..3 {
            assert_eq!(rx.recv_timeout(Duration::from_secs(2)), Ok(true));
        }
        assert!(group.spawn("late", || {}).is_err());
        assert_eq!(group.finish(Duration::from_secs(2)), 0);
    }

    #[test]
    fn pending_io_does_not_block_exit() {
        let group = Group::default();
        assert!(!group.wait(Duration::ZERO));
        let (tx, rx) = mpsc::channel::<()>();
        group
            .spawn("blocked", move || {
                let _ = rx.recv_timeout(Duration::from_secs(5));
            })
            .unwrap();
        assert_eq!(group.finish(Duration::ZERO), 1);
        drop(tx);
    }
}
