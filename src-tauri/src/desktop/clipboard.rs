use crate::model::CaptureInput;
use anyhow::{bail, Result};
use sha2::{Digest, Sha256};
pub trait ClipboardSource {
    fn sequence(&mut self) -> Option<u64> {
        None
    }
    fn read(&mut self) -> Result<Option<CaptureInput>>;
}
pub struct ClipboardMonitor<S: ClipboardSource> {
    source: S,
    last: Option<String>,
    sequence: Option<u64>,
}
fn fingerprint(input: &CaptureInput) -> String {
    match input {
        CaptureInput::Text(t) => format!("t:{:x}", Sha256::digest(t.as_bytes())),
        CaptureInput::Image(b) => format!("i:{:x}", Sha256::digest(b)),
    }
}
impl<S: ClipboardSource> ClipboardMonitor<S> {
    pub fn new(source: S) -> Self {
        Self {
            source,
            last: None,
            sequence: None,
        }
    }
    pub fn retry(&mut self) {
        self.last = None;
        self.sequence = None;
    }
    pub fn suppress(&mut self, input: &CaptureInput) {
        self.last = Some(fingerprint(input));
        self.sequence = self.source.sequence();
    }
    pub fn tick(&mut self, paused: bool) -> Result<Option<CaptureInput>> {
        if paused {
            return Ok(None);
        }
        let sequence = self.source.sequence();
        if sequence.is_some() && sequence == self.sequence {
            return Ok(None);
        }
        let changed = sequence.is_some() && sequence != self.sequence;
        let value = self.source.read()?;
        self.sequence = sequence;
        if let Some(input) = value {
            let digest = fingerprint(&input);
            if !changed && self.last.as_ref() == Some(&digest) {
                return Ok(None);
            }
            self.last = Some(digest);
            Ok(Some(input))
        } else {
            self.last = None;
            Ok(None)
        }
    }
}
pub fn rgba_to_png(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>> {
    let pixels = u64::from(width) * u64::from(height);
    if pixels == 0 || pixels > 40_000_000 || pixels * 4 != rgba.len() as u64 {
        bail!("图片尺寸或数据无效（最大 40MP）");
    }
    let image = image::RgbaImage::from_raw(width, height, rgba.to_vec())
        .ok_or_else(|| anyhow::anyhow!("图片数据无效"))?;
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgba8(image).write_to(&mut out, image::ImageFormat::Png)?;
    let bytes = out.into_inner();
    if bytes.len() > 20 * 1024 * 1024 {
        bail!("图片超过 20 MiB");
    }
    Ok(bytes)
}
#[cfg(feature = "desktop")]
pub struct SystemClipboard(pub arboard::Clipboard);
#[cfg(feature = "desktop")]
impl ClipboardSource for SystemClipboard {
    fn sequence(&mut self) -> Option<u64> {
        #[cfg(target_os = "macos")]
        {
            Some(objc2_app_kit::NSPasteboard::generalPasteboard().changeCount() as u64)
        }
        #[cfg(windows)]
        {
            Some(
                unsafe { windows::Win32::System::DataExchange::GetClipboardSequenceNumber() }
                    as u64,
            )
        }
    }
    fn read(&mut self) -> Result<Option<CaptureInput>> {
        match self.0.get_image() {
            Ok(image) => {
                return Ok(Some(CaptureInput::Image(rgba_to_png(
                    u32::try_from(image.width)?,
                    u32::try_from(image.height)?,
                    &image.bytes,
                )?)))
            }
            Err(arboard::Error::ContentNotAvailable) => {}
            Err(e) => return Err(e.into()),
        }
        match self.0.get_text() {
            Ok(t) if t.is_empty() => Ok(None),
            Ok(t) => Ok(Some(CaptureInput::Text(t))),
            Err(arboard::Error::ContentNotAvailable) => Ok(None),
            Err(e) => Err(e.into()),
        }
    }
}
