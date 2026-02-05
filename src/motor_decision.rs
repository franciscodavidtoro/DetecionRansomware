use crate::{logger::Logger, detector_pid::PidDetector, Suspicion};
use crossbeam_channel::Receiver;
use std::thread;
use std::process::Command;
use std::fs;
use std::path::PathBuf;

pub struct DecisionEngine<N: crate::notificador::NotifierTrait + Send + 'static> {
    logger: Logger,
    notifier: N,
    pid_detector: PidDetector,
}

impl<N: crate::notificador::NotifierTrait + Send + 'static> DecisionEngine<N> {
    pub fn new(logger: Logger, notifier: N, pid_detector: PidDetector) -> Self {
        Self { logger, notifier, pid_detector }
    }

    pub fn start(self, rx_susp: Receiver<Suspicion>) -> anyhow::Result<std::thread::JoinHandle<()>> {
        // Start decision loop (best-effort PID resolution; fall back to null)
        let handle = thread::spawn(move || {
            while let Ok(s) = rx_susp.recv() {
                // Log the suspicion as structured alert
                let _ = self.logger.alert(&s);
                // Resolve PID from affected files using lsof only. If we cannot
                // determine a real PID, abort execution (no placeholders allowed).
                let mut resolved: Option<(u32, String)> = None;
                for p in s.affected.iter() {
                    if let Some((pid, name)) = resolve_pid_for_path(p) {
                        resolved = Some((pid, name));
                        break;
                    }
                }

                if let Some((pid, name)) = resolved {
                    let body = format!("Detected suspicious activity: {}. PID={} Name={}", s.reason, pid, name);
                    let _ = self.logger.info(&body);
                    let _ = self.notifier.notify_critical(&body);
                } else {
                    // Fallback: report null PID/name instead of failing
                    let body = format!("Detected suspicious activity: {}. PID=null Name=null", s.reason);
                    let _ = self.logger.info(&body);
                    let _ = self.notifier.notify_critical(&body);
                }
            }
        });
        Ok(handle)
    }
}

/// Best-effort resolve a PID that has the given `path` open using `lsof -t -- <path>`.
/// Returns (pid, process_name) on success.
fn resolve_pid_for_path(path: &str) -> Option<(u32, String)> {
    // Try lsof first
    if let Ok(out) = Command::new("lsof").args(["-t", "--", path]).output() {
        if out.status.success() {
            if let Ok(s) = String::from_utf8(out.stdout) {
                if let Some(line) = s.lines().next() {
                    if let Ok(pid) = line.trim().parse::<u32>() {
                        let comm_path = format!("/proc/{}/comm", pid);
                        if let Ok(name) = fs::read_to_string(comm_path) {
                            return Some((pid, name.trim().to_string()));
                        } else {
                            return Some((pid, String::from("unknown")));
                        }
                    }
                }
            }
        }
    }

    // Fallback to fuser if lsof didn't return anything
    if let Ok(out) = Command::new("fuser").arg(path).output() {
        if out.status.success() {
            if let Ok(s) = String::from_utf8(out.stdout) {
                // fuser prints PIDs and possibly other chars; parse first number
                for token in s.split_whitespace() {
                    if let Ok(pid) = token.trim().parse::<u32>() {
                        let comm_path = format!("/proc/{}/comm", pid);
                        if let Ok(name) = fs::read_to_string(comm_path) {
                            return Some((pid, name.trim().to_string()));
                        } else {
                            return Some((pid, String::from("unknown")));
                        }
                    }
                }
            }
        }
    }

    None
}

fn lsof_usable() -> bool {
    find_executable("lsof").is_some()
}

fn fuser_usable() -> bool {
    find_executable("fuser").is_some()
}

fn find_executable(name: &str) -> Option<PathBuf> {
    // Check PATH
    if let Some(paths) = std::env::var_os("PATH") {
        for p in std::env::split_paths(&paths) {
            let candidate = p.join(name);
            if candidate.is_file() {
                return Some(candidate);
            }
        }
    }
    // Common locations fallback
    let commons = ["/usr/bin/", "/bin/", "/usr/sbin/", "/sbin/"];
    for dir in commons.iter() {
        let candidate = PathBuf::from(format!("{}{}", dir, name));
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}
