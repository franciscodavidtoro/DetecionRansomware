mod prelude {
    pub use crossbeam_channel::unbounded;
    pub use anyhow::Result;
}

use prelude::*;
use detecion_ransomware::config::Config;
use detecion_ransomware::detector_comportamiento::ComportamientoDetector;
use detecion_ransomware::detector_pid::PidDetector;
use detecion_ransomware::logger::Logger;
use detecion_ransomware::monitor_fs::FsMonitor;
use detecion_ransomware::monitor_proc::ProcMonitor;
use detecion_ransomware::motor_decision::DecisionEngine;
use detecion_ransomware::notificador::Notifier;

fn main() -> Result<()> {
    let cfg = Config::load_default()?;
    let logger = Logger::new(&cfg)?;
    logger.info("Starting DetecionRansomware")?;

    // Channels
    let (fs_tx, fs_rx) = unbounded();
    let (proc_tx, proc_rx) = unbounded();
    let (susp_tx, susp_rx) = unbounded();

    // Monitors (simulados por ahora)
    let _fs_handle = FsMonitor::start(fs_tx.clone())?;
    let _proc_handle = ProcMonitor::start(proc_tx.clone())?;

    // Detector de comportamiento
    let comportamiento = ComportamientoDetector::new(fs_rx, susp_tx.clone());
    let _comp_handle = comportamiento.start()?;

    // Detector de PID
    let pid_detector = PidDetector::new(proc_rx);

    // Motor de decision
    let notifier = Notifier::new(&cfg);
    let decision = DecisionEngine::new(logger.clone(), notifier, pid_detector);
    decision.start(susp_rx)?;

    // Main loop: wait for Ctrl+C
    ctrlc::set_handler(move || {
        // graceful shutdown would be implemented here
        println!("Shutdown requested");
        std::process::exit(0);
    })?;

    // Keep main alive
    loop {
        std::thread::park();
    }
}
