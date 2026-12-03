use lightpaste_lib::history::make_thumbnail;
#[test]
fn thumbnail_resizes_to_96_and_rejects_invalid_data() {
    let mut out = std::io::Cursor::new(Vec::new());
    image::DynamicImage::new_rgba8(800, 400)
        .write_to(&mut out, image::ImageFormat::Png)
        .unwrap();
    let bytes = make_thumbnail(&out.into_inner()).unwrap();
    let thumb = image::load_from_memory(&bytes).unwrap();
    assert_eq!((thumb.width(), thumb.height()), (96, 48));
    assert!(make_thumbnail(b"invalid").is_err());
}
