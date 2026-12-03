use lightpaste_lib::{
    history::HistoryStore,
    model::{CaptureInput, SearchRequest},
};
#[test]
fn unicode_tag_and_quoted_tag_search() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = HistoryStore::open(&dir.path().canonicalize().unwrap().join("data")).unwrap();
    let id = db
        .capture(CaptureInput::Text("项目 😀 release".into()), 1)
        .unwrap()
        .unwrap();
    let tag = db.create_tag(" 工作 ").unwrap();
    let spaced = db.create_tag("标签 名").unwrap();
    db.set_tags(&id, vec![tag.id.clone(), spaced.id.clone()])
        .unwrap();
    for q in ["项目 😀 #工作", "#\"标签 名\"", "RELEASE #工作"] {
        assert_eq!(
            db.search(SearchRequest {
                query: q.into(),
                ..Default::default()
            })
            .unwrap()
            .total,
            1
        );
    }
    assert_eq!(
        db.search(SearchRequest {
            query: "missing #工作".into(),
            ..Default::default()
        })
        .unwrap()
        .total,
        0
    );
    let english = db.create_tag("Work").unwrap();
    assert_eq!(db.create_tag(" work ").unwrap().id, english.id);
    db.delete_tag(&tag.id).unwrap();
    assert!(db.detail(&id).is_ok());
    assert_eq!(
        db.search(SearchRequest {
            query: "#工作".into(),
            ..Default::default()
        })
        .unwrap()
        .total,
        0
    );
    db.delete(&id).unwrap();
    assert_eq!(db.search(SearchRequest::default()).unwrap().total, 0);
}
#[test]
fn pagination_and_invalid_parameters() {
    let dir = tempfile::tempdir().unwrap();
    let mut db = HistoryStore::open(&dir.path().canonicalize().unwrap().join("data")).unwrap();
    for i in 0..55 {
        db.capture(CaptureInput::Text(format!("entry {i}")), i)
            .unwrap();
    }
    let page = db.search(SearchRequest::default()).unwrap();
    assert_eq!(page.items.len(), 50);
    assert_eq!(page.total, 55);
    assert_eq!(
        db.search(SearchRequest {
            offset: 50,
            ..Default::default()
        })
        .unwrap()
        .items
        .len(),
        5
    );
    assert!(db
        .search(SearchRequest {
            limit: 1000,
            ..Default::default()
        })
        .is_err());
    assert!(db.create_tag("   ").is_err());
    assert!(db.set_tags("missing", vec![]).is_err());
    assert!(db
        .search(SearchRequest {
            query: "#\"unterminated".into(),
            ..Default::default()
        })
        .is_err());
}
