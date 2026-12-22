use super::image::Image;

fn gradient(w: u32, h: u32) -> Image {
    let rgba = (0..w * h)
        .flat_map(|i| [(i % w) as u8, (i / w) as u8, 77, 255])
        .collect();
    Image {
        width: w,
        height: h,
        rgba,
    }
}

#[test]
fn png_round_trip_is_lossless() {
    let dir = std::env::temp_dir().join(format!("pulse-png-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("g.png");
    let img = gradient(37, 11);
    img.write_png(&path).unwrap();
    assert_eq!(Image::read_png(&path).unwrap(), img);
    std::fs::remove_file(&path).unwrap();
    std::fs::remove_dir(&dir).unwrap();
}

// TC-037: the tolerance separates anti-aliasing noise from a real layout change.
#[test]
fn diff_counts_only_pixels_beyond_tolerance() {
    let a = gradient(10, 10);
    let mut b = a.clone();
    b.rgba[0] = b.rgba[0].saturating_add(2);
    b.rgba[4 * 5 + 1] = b.rgba[4 * 5 + 1].saturating_add(40);
    let d = a.diff(&b, 3).unwrap();
    assert_eq!((d.pixels, d.differing, d.max_channel), (100, 1, 40));
    assert_eq!(a.diff(&a, 0).unwrap().differing, 0);
}

#[test]
fn diff_rejects_a_different_size() {
    assert!(gradient(4, 4).diff(&gradient(4, 5), 0).is_err());
}
