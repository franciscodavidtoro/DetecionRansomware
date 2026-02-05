use crate::config::Config;

pub trait NotifierTrait {
    fn notify_critical(&self, message: &str) -> anyhow::Result<()>;
}

pub struct Notifier;

impl Notifier {
    pub fn new(_cfg: &Config) -> Self {
        Self {}
    }
}

#[cfg(target_os = "windows")]
impl NotifierTrait for Notifier {
    fn notify_critical(&self, message: &str) -> anyhow::Result<()> {
        // Placeholder: on Windows implement Windows Notification Platform or Event Log.
        println!("[Windows Notify] {}", message);
        Ok(())
    }
}

#[cfg(unix)]
impl NotifierTrait for Notifier {
    fn notify_critical(&self, message: &str) -> anyhow::Result<()> {
        // Placeholder: prefer DBus notifications if available, fallback to syslog.
        println!("[Unix Notify] {}", message);
        Ok(())
    }
}
