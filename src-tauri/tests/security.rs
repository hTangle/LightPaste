use lightpaste_lib::security::{open, seal, FileKeyProvider, KeyProvider};

#[test]
fn roundtrip_unicode_and_image() {
    let dir = tempfile::tempdir().unwrap();
    let provider = FileKeyProvider::new(dir.path().canonicalize().unwrap().join("private/key"));
    let key = provider.load_or_create(false).unwrap();
    for bytes in ["你好 😀".as_bytes(), &[0, 255, 137, 80, 78, 71]] {
        let encrypted = seal(&key, "id", "clip", bytes).unwrap();
        assert_eq!(open(&key, "id", "clip", &encrypted).unwrap(), bytes);
    }
}
#[test]
fn tampered_ciphertext_and_aad_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let key = FileKeyProvider::new(dir.path().canonicalize().unwrap().join("key"))
        .load_or_create(false)
        .unwrap();
    let mut value = seal(&key, "id", "clip", b"secret").unwrap();
    assert!(open(&key, "different", "clip", &value).is_err());
    assert!(open(&key, "id", "tag", &value).is_err());
    let last = value.len() - 1;
    value[last] ^= 1;
    assert!(open(&key, "id", "clip", &value).is_err());
}
#[test]
fn nonce_changes_each_write() {
    let dir = tempfile::tempdir().unwrap();
    let key = FileKeyProvider::new(dir.path().canonicalize().unwrap().join("key"))
        .load_or_create(false)
        .unwrap();
    assert_ne!(
        seal(&key, "id", "clip", b"same").unwrap(),
        seal(&key, "id", "clip", b"same").unwrap()
    );
}
#[test]
fn missing_key_with_existing_data_rejected() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("key");
    assert!(FileKeyProvider::new(path.clone())
        .load_or_create(true)
        .is_err());
    assert!(!path.exists());
}
#[test]
fn invalid_key_not_overwritten() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("key");
    std::fs::write(&path, b"broken").unwrap();
    assert!(FileKeyProvider::new(path.clone())
        .load_or_create(false)
        .is_err());
    assert_eq!(std::fs::read(path).unwrap(), b"broken");
}
#[cfg(unix)]
#[test]
fn symlink_rejected_and_permissions_restricted() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().canonicalize().unwrap().join("private/key");
    FileKeyProvider::new(path.clone())
        .load_or_create(false)
        .unwrap();
    assert_eq!(
        std::fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(
        std::fs::metadata(path.parent().unwrap())
            .unwrap()
            .permissions()
            .mode()
            & 0o777,
        0o700
    );
    let link = dir.path().canonicalize().unwrap().join("link");
    symlink(&path, &link).unwrap();
    assert!(FileKeyProvider::new(link).load_or_create(false).is_err());
}
