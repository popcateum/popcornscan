use image::{ImageDecoder, codecs::webp::WebPDecoder};
use std::io::Cursor;

fn riff(body: &[u8]) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(body.len() + 12);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(4 + body.len() as u32).to_le_bytes());
    bytes.extend_from_slice(b"WEBP");
    bytes.extend_from_slice(body);
    bytes
}

// Preserve the browser's compressed pixels without a second lossy encode.
// Retain only a single image bitstream and optional transparency. Canvas
// encoders can emit an sRGB ICC profile even after all source metadata is gone.
pub(crate) fn static_webp(raw: &[u8]) -> Option<Vec<u8>> {
    if raw.len() > 128 * 1024
        || raw.get(..4)? != b"RIFF"
        || raw.get(8..12)? != b"WEBP"
        || u32::from_le_bytes(raw.get(4..8)?.try_into().ok()?) as usize != raw.len() - 8
    {
        return None;
    }
    let mut frame = None;
    let mut alpha = None;
    let mut chunks = &raw[12..];
    while !chunks.is_empty() {
        let size = u32::from_le_bytes(chunks.get(4..8)?.try_into().ok()?) as usize;
        let whole = chunks.get(..8usize.checked_add(size)?.checked_add(size % 2)?)?;
        match &whole[..4] {
            b"VP8 " | b"VP8L" => {
                if frame.replace(whole).is_some() {
                    return None;
                }
            }
            b"ALPH" => {
                if alpha.replace(whole).is_some() {
                    return None;
                }
            }
            b"ANIM" | b"ANMF" => return None,
            b"VP8X" if size != 10 || whole[8] & 2 != 0 => return None,
            _ => {}
        }
        chunks = &chunks[whole.len()..];
    }
    let frame = frame?;
    let simple = riff(frame);
    // Inspect the frame's own dimensions before decoding, independently of
    // the outer canvas header, which can claim a smaller image.
    let (w, h) = WebPDecoder::new(Cursor::new(&simple)).ok()?.dimensions();
    if !(32..=512).contains(&w) || w != h {
        return None;
    }
    let result = if let Some(alpha) = alpha {
        if &frame[..4] != b"VP8 " {
            return None;
        }
        let mut body = b"VP8X\x0a\0\0\0\x10\0\0\0".to_vec();
        body.extend_from_slice(&(w - 1).to_le_bytes()[..3]);
        body.extend_from_slice(&(h - 1).to_le_bytes()[..3]);
        body.extend_from_slice(alpha);
        body.extend_from_slice(frame);
        riff(&body)
    } else {
        simple
    };
    let decoder = WebPDecoder::new(Cursor::new(&result)).ok()?;
    let mut pixels = vec![0u8; decoder.total_bytes() as usize];
    decoder.read_image(&mut pixels).ok()?;
    Some(result)
}
