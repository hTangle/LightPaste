use lightpaste_lib::desktop::preview_window::preview_size;
#[test]
fn preview_is_large_but_fits_monitor() {
    assert_eq!(preview_size(1440.0, 900.0), (1000.0, 760.0));
    assert_eq!(preview_size(800.0, 600.0), (720.0, 520.0));
}
