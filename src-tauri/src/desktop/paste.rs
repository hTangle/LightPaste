pub enum PasteOutcome {
    Pasted,
    CopiedOnly(String),
}
pub trait PastePlatform {
    fn allowed(&self) -> bool;
    fn restore(&mut self) -> bool;
    fn target_matches(&self) -> bool;
    fn send(&mut self) -> bool;
}
pub fn attempt_paste(platform: &mut impl PastePlatform, enabled: bool) -> PasteOutcome {
    if !enabled {
        return PasteOutcome::CopiedOnly("已复制，可手动粘贴".into());
    }
    if !platform.allowed() {
        return PasteOutcome::CopiedOnly(
            "已复制；自动粘贴需要系统辅助功能权限，请在系统设置中授权".into(),
        );
    }
    if !platform.restore() || !platform.target_matches() {
        return PasteOutcome::CopiedOnly("已复制；目标窗口不可用，请手动粘贴".into());
    }
    if platform.send() {
        PasteOutcome::Pasted
    } else {
        PasteOutcome::CopiedOnly("已复制；模拟粘贴失败，请手动粘贴".into())
    }
}
