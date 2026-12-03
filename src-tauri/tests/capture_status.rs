use lightpaste_lib::desktop::status::CaptureStatus;
#[test]
fn transient_error_clears_after_success_without_hiding_fatal_error() {
    let mut status = CaptureStatus::default();
    status.failed("剪贴板暂时不可用".into());
    assert_eq!(status.message(), Some("剪贴板暂时不可用".into()));
    status.succeeded();
    assert_eq!(status.message(), None);
    status.fatal("密钥文件丢失".into());
    status.succeeded();
    assert_eq!(status.message(), Some("密钥文件丢失".into()));
}
