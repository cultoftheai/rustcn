//! Images cut to a ratio, like CSS `object-fit: cover`, that keep their rounded corners.

use std::sync::Arc;

use gpui::{App, Asset, ImageAssetLoader, ImageCacheError, ImageSource, RenderImage, Resource};
use image::{Frame, ImageBuffer, Rgba, imageops};

/// The middle of `source`, cut to `ratio` (width / height). Show it with `img` in a box of the
/// same ratio, for example the child of an [`AspectRatio`](crate::AspectRatio).
///
/// GPUI paints an `ObjectFit::Cover` image larger than its box and clips it to a rectangle, so
/// the rounded corners of the image fall outside the box. A cut image has the ratio of its box
/// and is painted inside it, with its corners. A source that is not a path, a URI or an asset
/// is returned unchanged.
pub fn cover_image(source: impl Into<ImageSource>, ratio: f32) -> ImageSource {
    match source.into() {
        ImageSource::Resource(resource) => {
            let key = (resource, ratio.to_bits());
            ImageSource::Custom(Arc::new(move |window, cx| {
                window.use_asset::<CoverImage>(&key, cx)
            }))
        }
        source => source,
    }
}

/// Loads an image and cuts it to a ratio, given as the bits of an `f32`. GPUI caches the cut
/// image, so it is cut once.
enum CoverImage {}

impl Asset for CoverImage {
    type Source = (Resource, u32);
    type Output = Result<Arc<RenderImage>, ImageCacheError>;

    fn load(
        (resource, ratio): Self::Source,
        cx: &mut App,
    ) -> impl Future<Output = Self::Output> + Send + 'static {
        let original = ImageAssetLoader::load(resource, cx);
        async move {
            let original = original.await?;
            Ok(Arc::new(crop(&original, f32::from_bits(ratio))))
        }
    }
}

/// Cuts every frame of `image` to its middle part with the given ratio.
fn crop(image: &RenderImage, ratio: f32) -> RenderImage {
    let frames: Vec<Frame> = (0..image.frame_count())
        .filter_map(|ix| crop_frame(image, ix, ratio))
        .collect();
    RenderImage::new(frames)
}

fn crop_frame(image: &RenderImage, ix: usize, ratio: f32) -> Option<Frame> {
    let size = image.size(ix);
    let (width, height) = (u32::from(size.width), u32::from(size.height));
    let pixels = image.as_bytes(ix)?.to_vec();
    let buffer = ImageBuffer::<Rgba<u8>, _>::from_raw(width, height, pixels)?;
    let (x, y, w, h) = cover_rect(width, height, ratio);
    let cut = imageops::crop_imm(&buffer, x, y, w, h).to_image();
    Some(Frame::from_parts(cut, 0, 0, image.delay(ix)))
}

/// The middle rectangle `(x, y, width, height)` of a `width` x `height` image with the
/// given ratio.
fn cover_rect(width: u32, height: u32, ratio: f32) -> (u32, u32, u32, u32) {
    if width as f32 / height as f32 > ratio {
        let cut_width = ((height as f32 * ratio).round() as u32).clamp(1, width);
        ((width - cut_width) / 2, 0, cut_width, height)
    } else {
        let cut_height = ((width as f32 / ratio).round() as u32).clamp(1, height);
        (0, (height - cut_height) / 2, width, cut_height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cover_rect_keeps_the_middle() {
        assert_eq!(cover_rect(900, 600, 1.), (150, 0, 600, 600));
        assert_eq!(cover_rect(120, 120, 16. / 9.), (0, 26, 120, 68));
        assert_eq!(cover_rect(120, 120, 9. / 16.), (26, 0, 68, 120));
        assert_eq!(cover_rect(160, 90, 16. / 9.), (0, 0, 160, 90));
    }

    #[test]
    fn crop_cuts_every_frame_to_the_ratio() {
        let pixels: Vec<u8> = (0..4 * 2).flat_map(|ix| [ix as u8, 0, 0, 255]).collect();
        let frame = Frame::new(ImageBuffer::from_raw(4, 2, pixels).expect("4 x 2 pixels"));
        let cut = crop(&RenderImage::new(vec![frame]), 1.);
        assert_eq!(cut.frame_count(), 1);
        assert_eq!(cut.size(0), gpui::size(2.into(), 2.into()));
        let first_column: Vec<u8> = cut
            .as_bytes(0)
            .expect("frame")
            .chunks(4)
            .map(|p| p[0])
            .collect();
        assert_eq!(first_column, vec![1, 2, 5, 6]);
    }
}
