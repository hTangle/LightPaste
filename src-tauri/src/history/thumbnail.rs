use anyhow::{bail, Result};
pub fn make_thumbnail(png: &[u8]) -> Result<Vec<u8>> {
    if png.len() > 20 * 1024 * 1024 {
        bail!("图片过大");
    }
    let reader =
        image::ImageReader::with_format(std::io::Cursor::new(png), image::ImageFormat::Png);
    let (w, h) = reader.into_dimensions()?;
    if u64::from(w) * u64::from(h) > 40_000_000 {
        bail!("图片尺寸过大");
    }
    let image =
        image::load_from_memory_with_format(png, image::ImageFormat::Png)?.thumbnail(96, 96);
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png)?;
    Ok(out.into_inner())
}
