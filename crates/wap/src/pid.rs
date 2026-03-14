use crate::error::WapError;
use crate::pal::{ColorRgba, WapPal, WAP_PALETTE_SIZE_BYTES};
use std::io::{Cursor, Read};

pub const WAP_PID_FLAG_TRANSPARENCY: u32 = 1 << 0;
pub const WAP_PID_FLAG_VIDEO_MEMORY: u32 = 1 << 1;
pub const WAP_PID_FLAG_SYSTEM_MEMORY: u32 = 1 << 2;
pub const WAP_PID_FLAG_MIRROR: u32 = 1 << 3;
pub const WAP_PID_FLAG_INVERT: u32 = 1 << 4;
pub const WAP_PID_FLAG_COMPRESSION: u32 = 1 << 5;
pub const WAP_PID_FLAG_LIGHTS: u32 = 1 << 6;
pub const WAP_PID_FLAG_EMBEDDED_PALETTE: u32 = 1 << 7;

#[derive(Debug)]
pub struct WapPid {
    pub file_desc: u32,
    pub flags: u32,
    pub width: u32,
    pub height: u32,
    pub offset_x: i32,
    pub offset_y: i32,
    /// Reserved fields from the PID binary header (purpose unknown)
    pub reserved_0: u32,
    pub reserved_1: u32,
    /// Decoded RGBA pixels in row-major order (width * height elements)
    pub pixels: Vec<ColorRgba>,
    /// Embedded palette, if WAP_PID_FLAG_EMBEDDED_PALETTE is set
    pub embedded_palette: Option<WapPal>,
}

fn read_u8(c: &mut Cursor<&[u8]>) -> Result<u8, WapError> {
    let mut b = [0u8; 1];
    c.read_exact(&mut b).map_err(|_| WapError::UnexpectedEof)?;
    Ok(b[0])
}

fn read_u32(c: &mut Cursor<&[u8]>) -> Result<u32, WapError> {
    let mut b = [0u8; 4];
    c.read_exact(&mut b).map_err(|_| WapError::UnexpectedEof)?;
    Ok(u32::from_le_bytes(b))
}

fn read_i32(c: &mut Cursor<&[u8]>) -> Result<i32, WapError> {
    let mut b = [0u8; 4];
    c.read_exact(&mut b).map_err(|_| WapError::UnexpectedEof)?;
    Ok(i32::from_le_bytes(b))
}

impl WapPid {
    /// Parse a PID image from raw bytes, using the provided external palette if no embedded one.
    pub fn parse(data: &[u8], palette: Option<&WapPal>) -> Result<Self, WapError> {
        let mut c = Cursor::new(data);

        let file_desc = read_u32(&mut c)?;
        let flags = read_u32(&mut c)?;
        let width = read_u32(&mut c)?;
        let height = read_u32(&mut c)?;
        let offset_x = read_i32(&mut c)?;
        let offset_y = read_i32(&mut c)?;
        let reserved_0 = read_u32(&mut c)?;
        let reserved_1 = read_u32(&mut c)?;

        // Read embedded palette if present
        let embedded_palette = if flags & WAP_PID_FLAG_EMBEDDED_PALETTE != 0 {
            let mut pal_data = vec![0u8; WAP_PALETTE_SIZE_BYTES];
            c.read_exact(&mut pal_data).map_err(|_| WapError::UnexpectedEof)?;
            Some(WapPal::parse(&pal_data)?)
        } else {
            None
        };

        let active_palette = embedded_palette.as_ref().or(palette);

        let total_pixels = (width as usize) * (height as usize);
        let mut pixel_indices = Vec::with_capacity(total_pixels);

        if flags & WAP_PID_FLAG_COMPRESSION != 0 {
            // RLE decompression
            while pixel_indices.len() < total_pixels {
                let count = read_u8(&mut c)?;
                if count == 0 {
                    // Read next byte as explicit pixel count, then read that many raw pixels
                    let explicit_count = read_u8(&mut c)? as usize;
                    for _ in 0..explicit_count {
                        if pixel_indices.len() >= total_pixels {
                            break;
                        }
                        pixel_indices.push(read_u8(&mut c)?);
                    }
                } else {
                    // Repeat pixel index 'value' for 'count' pixels
                    let value = read_u8(&mut c)?;
                    for _ in 0..count as usize {
                        if pixel_indices.len() >= total_pixels {
                            break;
                        }
                        pixel_indices.push(value);
                    }
                }
            }
        } else {
            // Raw pixel indices
            pixel_indices.resize(total_pixels, 0);
            c.read_exact(&mut pixel_indices).map_err(|_| WapError::UnexpectedEof)?;
        }

        // Map indices to RGBA using palette
        let pixels: Vec<ColorRgba> = pixel_indices
            .iter()
            .map(|&idx| {
                if let Some(pal) = active_palette {
                    let mut color = pal.colors[idx as usize];
                    // Apply transparency: index 0 is typically transparent
                    if flags & WAP_PID_FLAG_TRANSPARENCY != 0 && idx == 0 {
                        color.a = 0;
                    }
                    color
                } else {
                    // No palette: return greyscale
                    ColorRgba::new(idx, idx, idx, 255)
                }
            })
            .collect();

        Ok(WapPid {
            file_desc,
            flags,
            width,
            height,
            offset_x,
            offset_y,
            reserved_0,
            reserved_1,
            pixels,
            embedded_palette,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pal::{WapPal, WAP_PALETTE_SIZE_BYTES};

    fn make_palette() -> WapPal {
        let mut data = vec![0u8; WAP_PALETTE_SIZE_BYTES];
        // index 0 = black
        // index 1 = red
        data[3] = 255; // r of index 1
        // index 2 = green
        data[6] = 0;
        data[7] = 255;
        WapPal::parse(&data).unwrap()
    }

    fn make_pid_header(flags: u32, width: u32, height: u32) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&0x504944u32.to_le_bytes()); // file_desc "PID"
        data.extend_from_slice(&flags.to_le_bytes());
        data.extend_from_slice(&width.to_le_bytes());
        data.extend_from_slice(&height.to_le_bytes());
        data.extend_from_slice(&0i32.to_le_bytes()); // offset_x
        data.extend_from_slice(&0i32.to_le_bytes()); // offset_y
        data.extend_from_slice(&0u32.to_le_bytes()); // unk0
        data.extend_from_slice(&0u32.to_le_bytes()); // unk1
        data
    }

    #[test]
    fn test_parse_pid_raw() {
        let mut data = make_pid_header(0, 2, 2); // no flags, 2x2
        // pixel indices: 0, 1, 2, 1
        data.extend_from_slice(&[0u8, 1u8, 2u8, 1u8]);

        let pal = make_palette();
        let pid = WapPid::parse(&data, Some(&pal)).expect("parse failed");
        assert_eq!(pid.width, 2);
        assert_eq!(pid.height, 2);
        assert_eq!(pid.pixels.len(), 4);
        assert_eq!(pid.pixels[1].r, 255); // index 1 = red
    }

    #[test]
    fn test_parse_pid_rle() {
        // RLE: count=3, value=1 means repeat index 1 three times; count=0, explicit_count=1, then index 2
        let mut data = make_pid_header(WAP_PID_FLAG_COMPRESSION, 4, 1); // 4x1
        data.extend_from_slice(&[3u8, 1u8, 0u8, 1u8, 2u8]); // 3x(index=1), then 1x(index=2)

        let pal = make_palette();
        let pid = WapPid::parse(&data, Some(&pal)).expect("parse failed");
        assert_eq!(pid.pixels.len(), 4);
        assert_eq!(pid.pixels[0].r, 255); // index 1 = red
        assert_eq!(pid.pixels[3].g, 255); // index 2 = green
    }
}
