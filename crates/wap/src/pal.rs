use crate::error::WapError;

pub const WAP_PALETTE_SIZE_BYTES: usize = 768;
pub const WAP_COLORS_IN_PALETTE: usize = 256;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ColorRgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl ColorRgba {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        ColorRgba { r, g, b, a }
    }
}

#[derive(Debug, Clone)]
pub struct WapPal {
    pub colors: [ColorRgba; WAP_COLORS_IN_PALETTE],
}

impl WapPal {
    pub fn parse(data: &[u8]) -> Result<Self, WapError> {
        if data.len() < WAP_PALETTE_SIZE_BYTES {
            return Err(WapError::UnexpectedEof);
        }
        let mut colors = [ColorRgba::new(0, 0, 0, 255); WAP_COLORS_IN_PALETTE];
        for (i, color) in colors.iter_mut().enumerate() {
            color.r = data[i * 3];
            color.g = data[i * 3 + 1];
            color.b = data[i * 3 + 2];
            color.a = 255;
        }
        Ok(WapPal { colors })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_pal() {
        let mut data = vec![0u8; WAP_PALETTE_SIZE_BYTES];
        // Set first color to red
        data[0] = 255;
        data[1] = 0;
        data[2] = 0;
        // Set last color to blue
        data[255 * 3] = 0;
        data[255 * 3 + 1] = 0;
        data[255 * 3 + 2] = 255;

        let pal = WapPal::parse(&data).expect("parse failed");
        assert_eq!(pal.colors[0], ColorRgba::new(255, 0, 0, 255));
        assert_eq!(pal.colors[255], ColorRgba::new(0, 0, 255, 255));
        assert_eq!(pal.colors[1].a, 255);
    }

    #[test]
    fn test_parse_pal_too_short() {
        let data = vec![0u8; 10];
        assert!(WapPal::parse(&data).is_err());
    }
}
