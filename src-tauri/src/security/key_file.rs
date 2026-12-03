use anyhow::{bail, Context, Result};
use rand::{rngs::OsRng, RngCore};
use std::{
    fs::{self, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};
use zeroize::Zeroize;

pub struct SecretKey(pub(crate) [u8; 32]);
impl Drop for SecretKey {
    fn drop(&mut self) {
        self.0.zeroize();
    }
}
pub trait KeyProvider {
    fn load_or_create(&self, has_existing_data: bool) -> Result<SecretKey>;
}
pub struct FileKeyProvider {
    path: PathBuf,
}
impl FileKeyProvider {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }
}

fn reject_symlink(path: &Path) -> Result<()> {
    for ancestor in path.ancestors() {
        if let Ok(meta) = fs::symlink_metadata(ancestor) {
            if meta.file_type().is_symlink() {
                bail!("密钥路径不能包含符号链接");
            }
        }
    }
    Ok(())
}

pub fn restrict_permissions(path: &Path, directory: bool) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(
            path,
            fs::Permissions::from_mode(if directory { 0o700 } else { 0o600 }),
        )?;
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let who = std::process::Command::new("whoami")
            .arg("/user")
            .arg("/fo")
            .arg("csv")
            .arg("/nh")
            .creation_flags(0x08000000)
            .output()?;
        if !who.status.success() {
            bail!("无法识别当前用户权限");
        }
        let output = String::from_utf8(who.stdout)?;
        let sid = output
            .trim()
            .split(',')
            .nth(1)
            .context("无法识别用户 SID")?
            .trim_matches('"');
        if !sid.starts_with("S-1-") {
            bail!("用户 SID 无效");
        }
        let script = r#"$ErrorActionPreference='Stop'; $p=$env:LP_ACL_PATH; $sid=New-Object System.Security.Principal.SecurityIdentifier($env:LP_ACL_SID); $sys=New-Object System.Security.Principal.SecurityIdentifier('S-1-5-18'); if($env:LP_ACL_DIR -eq '1') { $acl=New-Object System.Security.AccessControl.DirectorySecurity; $inherit=[System.Security.AccessControl.InheritanceFlags]'ContainerInherit,ObjectInherit' } else { $acl=New-Object System.Security.AccessControl.FileSecurity; $inherit=[System.Security.AccessControl.InheritanceFlags]::None }; $acl.SetAccessRuleProtection($true,$false); foreach($s in @($sid,$sys)){ $rule=New-Object System.Security.AccessControl.FileSystemAccessRule($s,[System.Security.AccessControl.FileSystemRights]::FullControl,$inherit,[System.Security.AccessControl.PropagationFlags]::None,[System.Security.AccessControl.AccessControlType]::Allow); $acl.AddAccessRule($rule) }; Set-Acl -LiteralPath $p -AclObject $acl; $actual=Get-Acl -LiteralPath $p; foreach($r in $actual.Access){$identity=$r.IdentityReference.Translate([System.Security.Principal.SecurityIdentifier]).Value; if($identity -ne $sid.Value -and $identity -ne $sys.Value){throw 'Unexpected ACL entry'}}; if(-not $actual.AreAccessRulesProtected){throw 'ACL inheritance still enabled'}"#;
        let result = std::process::Command::new("powershell.exe")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .env("LP_ACL_PATH", path)
            .env("LP_ACL_SID", sid)
            .env("LP_ACL_DIR", if directory { "1" } else { "0" })
            .creation_flags(0x08000000)
            .output()?;
        if !result.status.success() {
            bail!("无法限制本地密钥权限");
        }
    }
    Ok(())
}

impl KeyProvider for FileKeyProvider {
    fn load_or_create(&self, has_existing_data: bool) -> Result<SecretKey> {
        reject_symlink(&self.path)?;
        let parent = self.path.parent().context("无效密钥路径")?;
        if !self.path.exists() {
            if has_existing_data {
                bail!("密钥文件丢失，已保留原历史；请从备份恢复密钥");
            }
            fs::create_dir_all(parent)?;
            restrict_permissions(parent, true)?;
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600).custom_flags(libc::O_NOFOLLOW);
            }
            let mut file = options.open(&self.path).context("创建密钥失败")?;
            restrict_permissions(&self.path, false)?;
            let mut raw = [0u8; 36];
            raw[..4].copy_from_slice(b"LPK1");
            OsRng
                .try_fill_bytes(&mut raw[4..])
                .context("随机密钥生成失败")?;
            let result = file.write_all(&raw).and_then(|_| file.sync_all());
            raw.zeroize();
            result.context("保存密钥失败")?;
        }
        restrict_permissions(parent, true)?;
        restrict_permissions(&self.path, false)?;
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW);
        }
        let mut file = options.open(&self.path)?;
        if !file.metadata()?.is_file() {
            bail!("密钥必须是普通文件");
        }
        let mut raw = Vec::new();
        Read::by_ref(&mut file).take(37).read_to_end(&mut raw)?;
        if raw.len() != 36 || &raw[..4] != b"LPK1" {
            raw.zeroize();
            bail!("密钥文件损坏或版本不支持，未修改原数据");
        }
        let mut key = [0; 32];
        key.copy_from_slice(&raw[4..]);
        raw.zeroize();
        Ok(SecretKey(key))
    }
}
