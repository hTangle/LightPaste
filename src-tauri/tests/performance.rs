use lightpaste_lib::{
    history::HistoryStore,
    model::{CaptureInput, SearchRequest},
};
#[test]
#[ignore = "5000-record performance check"]
fn searches_five_thousand_records() {
    let dir = tempfile::tempdir().unwrap();
    let mut store = HistoryStore::open(&dir.path().canonicalize().unwrap().join("data")).unwrap();
    for i in 0..5000 {
        store
            .capture(
                CaptureInput::Text(format!("项目记录 {i} 内容摘要 searchable")),
                i,
            )
            .unwrap();
    }
    let start = std::time::Instant::now();
    let result = store
        .search(SearchRequest {
            query: "4999 searchable".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(result.total, 1);
    let elapsed = start.elapsed();
    println!("5000 record search: {elapsed:?}");
    assert!(elapsed < std::time::Duration::from_millis(300));
}
