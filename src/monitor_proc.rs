use crate::ProcessInfo;
use crossbeam_channel::Sender;
use std::thread;
use std::time::Duration;

pub struct ProcMonitor;

impl ProcMonitor {
    /// Start a simulated process monitor that emits simple info occasionally.
    pub fn start(tx: Sender<ProcessInfo>) -> anyhow::Result<std::thread::JoinHandle<()>> {
        let handle = thread::spawn(move || loop {
            let p = ProcessInfo {
                pid: 1234,
                name: "simulated_bad_actor".to_string(),
                user: Some("nobody".to_string()),
                exe_path: Some("/usr/bin/simbad".to_string()),
            };
            if tx.send(p).is_err() {
                break;
            }
            thread::sleep(Duration::from_secs(1));
        });
        Ok(handle)
    }
}
