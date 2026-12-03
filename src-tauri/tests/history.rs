use lightpaste_lib::{
    history::HistoryStore,
    model::{CaptureInput, SearchRequest, Settings},
};
fn store(dir: &tempfile::TempDir) -> HistoryStore {
    HistoryStore::open(&dir.path().canonicalize().unwrap().join("data")).unwrap()
}
fn text(value: &str) -> CaptureInput {
    CaptureInput::Text(value.to_owned())
}
#[test]
fn restart_preserves_favorites_tags_and_deduplicates() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    let id = db
        .capture(text("项目 😀 secret unique"), 100)
        .unwrap()
        .unwrap();
    db.set_favorite(&id, true).unwrap();
    let tag = db.create_tag("工作").unwrap();
    db.set_tags(&id, vec![tag.id.clone()]).unwrap();
    assert_eq!(
        db.capture(text("项目 😀 secret unique"), 200).unwrap(),
        Some(id.clone())
    );
    drop(db);
    let db = store(&dir);
    let clip = db.detail(&id).unwrap();
    assert!(clip.favorite);
    assert_eq!(clip.tag_ids, vec![tag.id]);
    assert_eq!(clip.copied_at, 200);
    assert_eq!(db.search(SearchRequest::default()).unwrap().total, 1);
    let raw = std::fs::read(dir.path().join("data/history.db")).unwrap();
    assert!(!raw
        .windows(b"secret unique".len())
        .any(|x| x == b"secret unique"));
    assert!(!raw.windows("工作".len()).any(|x| x == "工作".as_bytes()));
}
#[test]
fn edited_title_persists_and_is_searchable() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    let id = db.capture(text("original text"), 1).unwrap().unwrap();
    db.set_title(&id, "截图用途说明").unwrap();
    drop(db);
    let db = store(&dir);
    assert_eq!(db.detail(&id).unwrap().title, "截图用途说明");
    assert_eq!(
        db.search(SearchRequest {
            query: "用途说明".into(),
            ..Default::default()
        })
        .unwrap()
        .total,
        1
    );
}
#[cfg(target_os = "macos")]
#[test]
fn old_mac_default_migrates_to_option_space_but_custom_binding_remains() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    db.save_settings(Settings {
        shortcut: "Command+Shift+V".into(),
        ..Default::default()
    })
    .unwrap();
    drop(db);
    let mut db = store(&dir);
    assert_eq!(db.settings().shortcut, "Alt+Space");
    db.save_settings(Settings {
        shortcut: "Control+Alt+KeyP".into(),
        ..Default::default()
    })
    .unwrap();
    drop(db);
    assert_eq!(store(&dir).settings().shortcut, "Control+Alt+KeyP");
}
#[test]
fn missing_key_never_replaced() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    db.capture(text("secret"), 1).unwrap();
    drop(db);
    let path = dir.path().join("data");
    std::fs::remove_file(path.join("vault.key")).unwrap();
    assert!(HistoryStore::open(&path).is_err());
    assert!(!path.join("vault.key").exists());
}
#[test]
fn retention_and_count_preserve_favorites() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    let old = db.capture(text("favorite"), 0).unwrap().unwrap();
    db.set_favorite(&old, true).unwrap();
    db.capture(text("expired"), 0).unwrap();
    let now = 31 * 86400000;
    db.capture(text("new1"), now).unwrap();
    db.capture(text("new2"), now + 1).unwrap();
    db.save_settings(Settings {
        max_history: 1,
        ..Settings::default()
    })
    .unwrap();
    assert!(db.prune(now + 1).unwrap());
    assert!(!db.prune(now + 1).unwrap());
    let page = db.search(SearchRequest::default()).unwrap();
    assert_eq!(page.total, 2);
    assert!(db.detail(&old).unwrap().favorite);
}
#[test]
fn image_roundtrip_and_limits() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    let mut png = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgba8(2, 2)
        .write_to(&mut png, image::ImageFormat::Png)
        .unwrap();
    let id = db
        .capture(CaptureInput::Image(png.into_inner()), 1)
        .unwrap()
        .unwrap();
    assert_eq!(db.detail(&id).unwrap().width, Some(2));
    drop(db);
    assert_eq!(store(&dir).detail(&id).unwrap().width, Some(2));
    let mut db = store(&dir);
    assert!(db.capture(text(&"x".repeat(1024 * 1024 + 1)), 1).is_err());
    assert!(db
        .capture(CaptureInput::Image(vec![0; 20 * 1024 * 1024 + 1]), 1)
        .is_err());
}
#[test]
fn write_failure_keeps_index_and_settings_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = store(&dir);
    let id = db.capture(text("original"), 1).unwrap().unwrap();
    let conn = rusqlite::Connection::open(dir.path().join("data/history.db")).unwrap();
    conn.execute_batch("CREATE TRIGGER fail_update BEFORE UPDATE ON records BEGIN SELECT RAISE(ABORT, 'disk failure'); END;").unwrap();
    assert!(db.set_favorite(&id, true).is_err());
    assert!(!db.detail(&id).unwrap().favorite);
    assert!(db
        .save_settings(Settings {
            retention_days: 7,
            ..Settings::default()
        })
        .is_err());
    assert_eq!(db.settings().retention_days, 30);
}
