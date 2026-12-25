//! Pictures that are drawn anew for every frame.

use std::cell::RefCell;

use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

use crate::math::raster::Pixel;

/// Two buffers that take turns. The window still holds the last picture while the next one
/// is drawn, so with a single buffer every frame would allocate and clear a new one, which
/// takes up to a millisecond.
#[derive(Default)]
pub struct Pictures(RefCell<[Option<SharedPixelBuffer<Rgba8Pixel>>; 2]>);

impl Pictures {
    /// Let `draw` fill a picture of this size, which holds what an earlier frame left.
    pub fn next(&self, width: u32, height: u32, draw: impl FnOnce(&mut [Pixel])) -> Image {
        let mut buffers = self.0.borrow_mut();
        buffers.swap(0, 1);
        let mut buffer = buffers[0]
            .take()
            .filter(|buffer| (buffer.width(), buffer.height()) == (width, height))
            .unwrap_or_else(|| SharedPixelBuffer::new(width, height));
        draw(buffer.make_mut_bytes().as_chunks_mut().0);
        buffers[0] = Some(buffer.clone());
        Image::from_rgba8_premultiplied(buffer)
    }
}
