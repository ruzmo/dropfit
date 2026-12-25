use image::{
    codecs::jpeg::JpegEncoder, imageops::FilterType, DynamicImage, ImageDecoder, ImageFormat,
    ImageReader, RgbImage,
};
use std::io::Cursor;
pub struct Output {
    pub data: Vec<u8>,
    pub dimensions: (u32, u32),
    pub quality: u8,
}
pub struct Preview {
    pub before: RgbImage,
    pub after: RgbImage,
    pub original: (u32, u32),
    pub size: usize,
    pub result: Output,
}
pub fn decode(bytes: &[u8]) -> Result<RgbImage, String> {
    let reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .map_err(|e| e.to_string())?;
    match reader.format() {
        Some(ImageFormat::Jpeg) => {}
        Some(ImageFormat::Png) => {
            let png = image::codecs::png::PngDecoder::new(Cursor::new(bytes))
                .map_err(|_| "Unable to read this PNG.")?;
            if png.is_apng().map_err(|e| e.to_string())? {
                return Err("Animated PNGs aren’t supported. Choose a still image.".into());
            }
        }
        _ => return Err("Choose a JPEG or PNG image.".into()),
    }
    let mut decoder = reader
        .into_decoder()
        .map_err(|_| "Couldn’t read this image. Try a different file.")?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > 40_000_000 || w.max(h) > 32000 {
        return Err("Choose an image up to 40 MP and 32,000 px per side.".into());
    }
    let orientation = decoder.orientation().map_err(|e| e.to_string())?;
    let mut img = DynamicImage::from_decoder(decoder)
        .map_err(|_| "This file appears incomplete or damaged.")?;
    img.apply_orientation(orientation);
    if !img.color().has_alpha() {
        return Ok(img.into_rgb8());
    }
    let mut rgba = img.into_rgba8();
    for pixel in rgba.pixels_mut() {
        let a = u32::from(pixel[3]);
        for c in &mut pixel.0[..3] {
            *c = ((u32::from(*c) * a + 255 * (255 - a) + 127) / 255) as u8
        }
    }
    Ok(DynamicImage::ImageRgba8(rgba).into_rgb8())
}
fn encode(rgb: &RgbImage, quality: u8) -> Result<Output, String> {
    let mut data = vec![];
    JpegEncoder::new_with_quality(&mut data, quality)
        .encode_image(rgb)
        .map_err(|e| e.to_string())?;
    Ok(Output {
        data,
        dimensions: rgb.dimensions(),
        quality,
    })
}
pub fn fit(rgb: &RgbImage, cap: usize) -> Result<Output, String> {
    if cap < 10_000 {
        return Err("Choose a limit of at least 10 KB.".into());
    }
    let mut resized = None;
    loop {
        let frame = resized.as_ref().unwrap_or(rgb);
        let high = encode(frame, 94)?;
        if high.data.len() < cap {
            return Ok(high);
        }
        drop(high);
        let mut best = encode(frame, 64)?;
        if best.data.len() < cap {
            let (mut lo, mut hi) = (65, 93);
            while lo <= hi {
                let mid = (lo + hi) / 2;
                let test = encode(frame, mid)?;
                if test.data.len() < cap {
                    best = test;
                    lo = mid + 1
                } else {
                    hi = mid - 1
                }
            }
            return Ok(best);
        }
        let factor = ((cap as f64 / best.data.len() as f64).sqrt() * 0.94).min(0.88);
        let (w, h) = frame.dimensions();
        let scale = (f64::from(w.max(h)) * factor).floor().max(1.)
            / f64::from(rgb.width().max(rgb.height()));
        let width = (rgb.width() as f64 * scale).round().max(1.) as u32;
        let height = (rgb.height() as f64 * scale).round().max(1.) as u32;
        if (width, height) == (w, h) {
            return Err("Couldn’t fit this image.".into());
        }
        resized = Some(image::imageops::resize(
            rgb,
            width,
            height,
            FilterType::Triangle,
        ));
    }
}
fn thumbnail(img: &RgbImage) -> RgbImage {
    if img.width() <= 1024 && img.height() <= 460 {
        return img.clone();
    }
    let scale = (1024. / img.width() as f32).min(460. / img.height() as f32);
    image::imageops::thumbnail(
        img,
        (scale * img.width() as f32).round().max(1.) as u32,
        (scale * img.height() as f32).round().max(1.) as u32,
    )
}
pub fn process(data: &[u8], cap: usize) -> Result<Preview, String> {
    let rgb = decode(data)?;
    let original = rgb.dimensions();
    let before = thumbnail(&rgb);
    let result = fit(&rgb, cap)?;
    drop(rgb);
    let after = thumbnail(&decode(&result.data)?);
    Ok(Preview {
        before,
        after,
        original,
        size: data.len(),
        result,
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn several_limits() {
        let rgb = RgbImage::from_fn(960, 640, |x, y| {
            image::Rgb([(x * y) as u8, (x ^ y) as u8, (x * 43 + y * 17) as u8])
        });
        for cap in [10_000, 50_000, 200_000, 2_000_000] {
            let out = fit(&rgb, cap).unwrap();
            assert!(out.data.len() < cap);
            assert_eq!(decode(&out.data).unwrap().dimensions(), out.dimensions);
            assert!(out.dimensions.0 <= 960);
            assert!((out.dimensions.0 as i32 * 2 - out.dimensions.1 as i32 * 3).abs() <= 3);
            if cap == 2_000_000 {
                assert_eq!(out.dimensions, (960, 640));
                assert_eq!(out.quality, 94)
            }
        }
    }
    #[test]
    fn alpha_is_white() {
        let im = image::RgbaImage::from_pixel(2, 3, image::Rgba([0, 0, 0, 0]));
        let mut buf = Cursor::new(vec![]);
        im.write_to(&mut buf, ImageFormat::Png).unwrap();
        assert_eq!(
            decode(buf.get_ref()).unwrap().get_pixel(0, 0).0,
            [255, 255, 255]
        );
    }
    #[test]
    fn invalid() {
        assert!(decode(b"hello").is_err());
        assert!(fit(&RgbImage::new(1, 1), 1).is_err())
    }
    #[test]
    fn demo() {
        let p = process(include_bytes!("../assets/sample.png"), 50000).unwrap();
        assert!(p.result.data.len() < 50000);
        assert_eq!(p.original, (2048, 1280));
    }
}
