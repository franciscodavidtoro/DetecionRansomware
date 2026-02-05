use crate::{FileEvent, Suspicion};
use chrono::Utc;
use crossbeam_channel::{Receiver, Sender};
use std::thread;

pub struct ComportamientoDetector {
    rx: Receiver<FileEvent>,
    tx_susp: Sender<Suspicion>,
}

impl ComportamientoDetector {
    pub fn new(rx: Receiver<FileEvent>, tx_susp: Sender<Suspicion>) -> Self {
        Self { rx, tx_susp }
    }

    pub fn start(self) -> anyhow::Result<std::thread::JoinHandle<()>> {
        let handle = thread::spawn(move || {
            // Simple simulation: if we receive 3 events in short time, raise suspicion.
            use std::time::{Duration, Instant};
            let mut buffer = Vec::new();
            let window = Duration::from_secs(5);
            let mut first_ts = None;
            while let Ok(ev) = self.rx.recv() {
                // Debug print to confirm the detector receives filesystem events
                println!("[ComportamientoDetector] received: {:?} {}", ev.event, ev.path);
                if first_ts.is_none() {
                    first_ts = Some(Instant::now());
                }
                buffer.push(ev.path.clone());
                if first_ts.unwrap().elapsed() <= window && buffer.len() >= 3 {
                    let s = Suspicion {
                        reason: "burst_file_modifications".to_string(),
                        affected: buffer.clone(),
                        timestamp: Utc::now(),
                    };
                    let _ = self.tx_susp.send(s);
                    buffer.clear();
                    first_ts = None;
                }
            }
        });
        Ok(handle)
    }
}
