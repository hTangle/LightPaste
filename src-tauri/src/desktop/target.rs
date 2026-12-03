#[derive(Clone, PartialEq, Eq)]
pub struct TargetIdentity {
    pub window: isize,
    pub process: u32,
}
pub fn valid_target(saved: Option<&TargetIdentity>, current: Option<&TargetIdentity>) -> bool {
    matches!((saved,current),(Some(a),Some(b)) if a==b)
}
