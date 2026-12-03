#[derive(Default)]
pub struct CaptureStatus {
    fatal: Option<String>,
    transient: Option<String>,
}
impl CaptureStatus {
    pub fn fatal(&mut self, message: String) {
        self.fatal = Some(message);
    }
    pub fn failed(&mut self, message: String) {
        self.transient = Some(message);
    }
    pub fn succeeded(&mut self) {
        self.transient = None;
    }
    pub fn message(&self) -> Option<String> {
        self.fatal.clone().or_else(|| self.transient.clone())
    }
}
