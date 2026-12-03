use lightpaste_lib::{history::HistoryStore, model::SearchRequest};
#[test]
#[ignore = "requires isolated smoke data path"]
fn desktop_smoke_history_reopens_encrypted() {
    let path = std::path::PathBuf::from(std::env::var("LIGHTPASTE_SMOKE_DATA").unwrap());
    let store = HistoryStore::open(&path).unwrap();
    let page = store
        .search(SearchRequest {
            query: "#实机标签".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(page.total, 1);
    assert!(page.items[0].favorite);
    assert_eq!(
        store.detail(&page.items[0].id).unwrap().text.as_deref(),
        Some("LightPaste desktop smoke 中文 😀")
    );
    let image = store
        .search(SearchRequest {
            kind: Some("image".into()),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(image.total, 1);
    assert!(store.detail(&image.items[0].id).unwrap().png.is_some());
    let bytes = std::fs::read(path.join("history.db")).unwrap();
    for value in [
        "LightPaste desktop smoke 中文 😀".as_bytes(),
        "实机标签".as_bytes(),
        b"\x89PNG\r\n\x1a\n",
    ] {
        assert!(!bytes.windows(value.len()).any(|b| b == value));
    }
}
