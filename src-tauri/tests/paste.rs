use lightpaste_lib::desktop::paste::{attempt_paste, PasteOutcome, PastePlatform};
struct Platform {
    allowed: bool,
    valid: bool,
    restored: bool,
    sent: usize,
}
impl PastePlatform for Platform {
    fn allowed(&self) -> bool {
        self.allowed
    }
    fn restore(&mut self) -> bool {
        self.restored
    }
    fn target_matches(&self) -> bool {
        self.valid
    }
    fn send(&mut self) -> bool {
        self.sent += 1;
        true
    }
}
#[test]
fn denied_or_invalid_target_never_sends_keys() {
    for (allowed, valid, restored) in [
        (false, true, true),
        (true, false, true),
        (true, true, false),
    ] {
        let mut p = Platform {
            allowed,
            valid,
            restored,
            sent: 0,
        };
        assert!(matches!(
            attempt_paste(&mut p, true),
            PasteOutcome::CopiedOnly(_)
        ));
        assert_eq!(p.sent, 0);
    }
}
#[test]
fn disabled_paste_does_not_send_and_valid_target_sends_once() {
    let mut p = Platform {
        allowed: true,
        valid: true,
        restored: true,
        sent: 0,
    };
    assert!(matches!(
        attempt_paste(&mut p, false),
        PasteOutcome::CopiedOnly(_)
    ));
    assert_eq!(p.sent, 0);
    assert!(matches!(attempt_paste(&mut p, true), PasteOutcome::Pasted));
    assert_eq!(p.sent, 1);
}
