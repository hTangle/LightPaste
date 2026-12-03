use lightpaste_lib::desktop::target::{valid_target, TargetIdentity};
#[test]
fn reused_window_or_changed_process_is_rejected() {
    let saved = TargetIdentity {
        window: 12,
        process: 100,
    };
    assert!(valid_target(
        Some(&saved),
        Some(&TargetIdentity {
            window: 12,
            process: 100
        })
    ));
    assert!(!valid_target(
        Some(&saved),
        Some(&TargetIdentity {
            window: 12,
            process: 101
        })
    ));
    assert!(!valid_target(
        Some(&saved),
        Some(&TargetIdentity {
            window: 13,
            process: 100
        })
    ));
    assert!(!valid_target(Some(&saved), None));
    assert!(!valid_target(None, Some(&saved)));
}
