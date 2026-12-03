use anyhow::Result;
use lightpaste_lib::{
    desktop::clipboard::{rgba_to_png, ClipboardMonitor, ClipboardSource},
    model::CaptureInput,
};
struct Source {
    values: Vec<CaptureInput>,
}
impl ClipboardSource for Source {
    fn read(&mut self) -> Result<Option<CaptureInput>> {
        Ok(self.values.pop())
    }
}
#[test]
fn repeated_and_self_copied_content_not_recaptured() {
    let text = CaptureInput::Text("你好 😀".into());
    let mut monitor = ClipboardMonitor::new(Source {
        values: vec![text.clone(), text.clone()],
    });
    assert!(monitor.tick(false).unwrap().is_some());
    assert!(monitor.tick(false).unwrap().is_none());
    let mut monitor = ClipboardMonitor::new(Source {
        values: vec![text.clone()],
    });
    monitor.suppress(&text);
    assert!(monitor.tick(false).unwrap().is_none());
}
#[test]
fn paused_monitor_does_not_consume_clipboard() {
    let mut monitor = ClipboardMonitor::new(Source {
        values: vec![CaptureInput::Text("saved".into())],
    });
    assert!(monitor.tick(true).unwrap().is_none());
    assert!(monitor.tick(false).unwrap().is_some());
}
#[test]
fn same_content_new_system_sequence_is_captured_again() {
    struct Sequenced {
        number: u64,
    }
    impl ClipboardSource for Sequenced {
        fn sequence(&mut self) -> Option<u64> {
            self.number += 1;
            Some(self.number)
        }
        fn read(&mut self) -> Result<Option<CaptureInput>> {
            Ok(Some(CaptureInput::Text("same".into())))
        }
    }
    let mut monitor = ClipboardMonitor::new(Sequenced { number: 0 });
    assert!(monitor.tick(false).unwrap().is_some());
    assert!(monitor.tick(false).unwrap().is_some());
}
#[test]
fn invalid_dimensions_rejected_before_allocation() {
    assert!(rgba_to_png(0, 2, &[]).is_err());
    assert!(rgba_to_png(10000, 5000, &[]).is_err());
    assert!(rgba_to_png(2, 2, &[0; 4]).is_err());
    let png = rgba_to_png(1, 1, &[255, 0, 0, 255]).unwrap();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
}
