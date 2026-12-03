#![cfg(windows)]
use lightpaste_lib::security::{FileKeyProvider, KeyProvider};
#[test]
fn existing_everyone_access_is_removed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("private/vault.key");
    let provider = FileKeyProvider::new(path.clone());
    provider.load_or_create(false).unwrap();
    let status = std::process::Command::new("icacls")
        .arg(&path)
        .args(["/grant", "*S-1-1-0:R"])
        .status()
        .unwrap();
    assert!(status.success());
    provider.load_or_create(true).unwrap();
    let output=std::process::Command::new("powershell.exe").args(["-NoProfile","-NonInteractive","-Command","$ErrorActionPreference='Stop'; $a=Get-Acl -LiteralPath $env:LP_TEST_PATH; foreach($r in $a.Access){$r.IdentityReference.Translate([System.Security.Principal.SecurityIdentifier]).Value}"]).env("LP_TEST_PATH",&path).output().unwrap();
    assert!(output.status.success());
    assert!(!String::from_utf8_lossy(&output.stdout).contains("S-1-1-0"));
}
