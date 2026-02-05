use crate::FileEvent;
use chrono::Utc;
use crossbeam_channel::Sender;
use notify::{RecommendedWatcher, RecursiveMode, Watcher, EventKind};
use std::sync::mpsc::channel;
use std::path::PathBuf;

pub struct FsMonitor;

impl FsMonitor {
    /// Start a real file system monitor that watches the user's home directory.
    pub fn start(tx: Sender<FileEvent>) -> anyhow::Result<std::thread::JoinHandle<()>> {
        // Explicitly watch the specified Downloads folder in the user's home
        // as requested by the user: /home/david/Descargas
        let watch_path = PathBuf::from("/home/david/Descargas");
        println!("[FsMonitor] watching path: {}", watch_path.display());

        let handle = std::thread::spawn(move || {
            let (notify_tx, notify_rx) = channel();
            let mut watcher: RecommendedWatcher = match RecommendedWatcher::new(move |res| {
                if let Ok(evt) = res {
                    let _ = notify_tx.send(evt);
                }
            }, notify::Config::default()) {
                Ok(w) => w,
                Err(e) => {
                    eprintln!("Failed to create watcher: {}", e);
                    return;
                }
            };

            if let Err(e) = watcher.watch(&watch_path, RecursiveMode::Recursive) {
                eprintln!("Failed to watch {}: {}", watch_path.display(), e);
                return;
            }

            // Determine repo directory to ignore self-generated file events
            let repo_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));

            while let Ok(event) = notify_rx.recv() {
                for path in event.paths.iter() {
                    let file_path = path.to_string_lossy().to_string();
                    if path.starts_with(&repo_dir) {
                        // skip events produced by this repository (logs/build files)
                        continue;
                    }
                    let fe_type = match &event.kind {
                        EventKind::Modify(_m) => crate::FileEventType::Modified,
                        EventKind::Create(_c) => crate::FileEventType::Created,
                        EventKind::Remove(_r) => crate::FileEventType::Deleted,
                        EventKind::Other => crate::FileEventType::Modified,
                        _ => crate::FileEventType::Modified,
                    };
                    let ev = FileEvent {
                        path: file_path.clone(),
                        event: fe_type,
                        timestamp: Utc::now(),
                    };
                    // Debug print to help verify events are observed and forwarded
                    println!("[FsMonitor] event: {:?} -> {}", ev.event, file_path);
                    if tx.send(ev).is_err() {
                        return;
                    }
                }
            }
        });

        Ok(handle)
    }
}
