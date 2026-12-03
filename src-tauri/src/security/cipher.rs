use super::SecretKey;
use aes_gcm::{
    aead::{Aead, Payload},
    Aes256Gcm, KeyInit, Nonce,
};
use anyhow::{bail, Context, Result};
use rand::{rngs::OsRng, RngCore};

fn aad(id: &str, kind: &str) -> Vec<u8> {
    serde_json::to_vec(&(1, kind, id)).expect("string tuple serialization")
}
pub fn seal(key: &SecretKey, id: &str, kind: &str, plaintext: &[u8]) -> Result<Vec<u8>> {
    let cipher = Aes256Gcm::new_from_slice(&key.0).map_err(|_| anyhow::anyhow!("无效密钥"))?;
    let mut nonce = [0u8; 12];
    OsRng.try_fill_bytes(&mut nonce).context("随机数生成失败")?;
    let encrypted = cipher
        .encrypt(
            Nonce::from_slice(&nonce),
            Payload {
                msg: plaintext,
                aad: &aad(id, kind),
            },
        )
        .map_err(|_| anyhow::anyhow!("加密失败"))?;
    let mut value = b"LPE1".to_vec();
    value.extend_from_slice(&nonce);
    value.extend(encrypted);
    Ok(value)
}
pub fn open(key: &SecretKey, id: &str, kind: &str, envelope: &[u8]) -> Result<Vec<u8>> {
    if envelope.len() < 32 || &envelope[..4] != b"LPE1" {
        bail!("不支持或损坏的加密记录");
    }
    let cipher = Aes256Gcm::new_from_slice(&key.0).map_err(|_| anyhow::anyhow!("无效密钥"))?;
    cipher
        .decrypt(
            Nonce::from_slice(&envelope[4..16]),
            Payload {
                msg: &envelope[16..],
                aad: &aad(id, kind),
            },
        )
        .map_err(|_| anyhow::anyhow!("解密认证失败，原数据未修改"))
}
