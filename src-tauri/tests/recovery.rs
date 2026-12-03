use anyhow::Result;
use lightpaste_lib::{
    desktop::{
        clipboard::{ClipboardMonitor, ClipboardSource},
        worker::Worker,
    },
    model::CaptureInput,
};
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
struct Repeating;
impl ClipboardSource for Repeating {
    fn read(&mut self) -> Result<Option<CaptureInput>> {
        Ok(Some(CaptureInput::Text("retry".into())))
    }
}
#[test]
fn failed_capture_can_retry_same_content() {
    let mut monitor = ClipboardMonitor::new(Repeating);
    assert!(monitor.tick(false).unwrap().is_some());
    monitor.retry();
    assert!(monitor.tick(false).unwrap().is_some());
}
#[test]
fn shutdown_waits_for_started_write() {
    let finished = Arc::new(AtomicBool::new(false));
    let flag = finished.clone();
    let worker = Worker::spawn(move |_| {
        std::thread::sleep(std::time::Duration::from_millis(30));
        flag.store(true, Ordering::SeqCst);
    });
    worker.stop_and_join();
    assert!(finished.load(Ordering::SeqCst));
}
