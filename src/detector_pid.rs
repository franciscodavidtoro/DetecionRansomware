use crate::ProcessInfo;
use crossbeam_channel::Receiver;
use std::sync::{Arc, Mutex};

pub struct PidDetector {
    latest: Arc<Mutex<Option<ProcessInfo>>>,
}

impl PidDetector {
    /// Starts a background thread that continuously consumes `ProcessInfo` items
    /// and updates the latest-seen `ProcessInfo`. `query_latest` returns the
    /// last seen snapshot without draining the channel.
    pub fn new(rx: Receiver<ProcessInfo>) -> Self {
        let latest = Arc::new(Mutex::new(None));
        let latest_clone = latest.clone();
        std::thread::spawn(move || {
            while let Ok(p) = rx.recv() {
                let mut guard = latest_clone.lock().unwrap();
                *guard = Some(p);
            }
        });
        Self { latest }
    }

    /// Return the last seen `ProcessInfo`, if any.
    pub fn query_latest(&self) -> Option<ProcessInfo> {
        let guard = self.latest.lock().unwrap();
        guard.clone()
    }
}
