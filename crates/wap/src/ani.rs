use crate::error::WapError;
use std::io::{Cursor, Read};

pub const ANI_SIGNATURE: u32 = 0x00000900;

#[derive(Debug, Clone)]
pub struct AniAnimationFrame {
    pub triggered_event_flag: u16,
    pub unk0: u16,
    pub unk1: u16,
    pub unk2: u16,
    pub image_file_id: u16,
    pub duration: u16,
    pub unk3: u16,
    pub unk4: u16,
    pub unk5: u16,
    pub unk6: u8,
    pub unk7: u8,
    pub event_file_path: String,
}

#[derive(Debug)]
pub struct WapAni {
    pub signature: u32,
    pub unk0: u32,
    pub unk1: u32,
    pub image_set_path: String,
    pub unk2: u32,
    pub unk3: u32,
    pub unk4: u32,
    pub frames: Vec<AniAnimationFrame>,
}

fn read_u8(c: &mut Cursor<&[u8]>) -> Result<u8, WapError> {
    let mut b = [0u8; 1];
    c.read_exact(&mut b).map_err(|_| WapError::UnexpectedEof)?;
    Ok(b[0])
}

fn read_u16(c: &mut Cursor<&[u8]>) -> Result<u16, WapError> {
    let mut b = [0u8; 2];
    c.read_exact(&mut b).map_err(|_| WapError::UnexpectedEof)?;
    Ok(u16::from_le_bytes(b))
}

fn read_u32(c: &mut Cursor<&[u8]>) -> Result<u32, WapError> {
    let mut b = [0u8; 4];
    c.read_exact(&mut b).map_err(|_| WapError::UnexpectedEof)?;
    Ok(u32::from_le_bytes(b))
}

impl WapAni {
    pub fn parse(data: &[u8]) -> Result<Self, WapError> {
        let mut c = Cursor::new(data);

        let signature = read_u32(&mut c)?;
        let unk0 = read_u32(&mut c)?;
        let unk1 = read_u32(&mut c)?;
        let animation_frames_count = read_u32(&mut c)?;
        let image_set_path_length = read_u32(&mut c)?;

        let mut path_buf = vec![0u8; image_set_path_length as usize];
        c.read_exact(&mut path_buf).map_err(|_| WapError::UnexpectedEof)?;
        let image_set_path = String::from_utf8(path_buf).map_err(WapError::InvalidEncoding)?;

        let unk2 = read_u32(&mut c)?;
        let unk3 = read_u32(&mut c)?;
        let unk4 = read_u32(&mut c)?;

        let mut frames = Vec::with_capacity(animation_frames_count as usize);
        for _ in 0..animation_frames_count {
            let triggered_event_flag = read_u16(&mut c)?;
            let frame_unk0 = read_u16(&mut c)?;
            let frame_unk1 = read_u16(&mut c)?;
            let frame_unk2 = read_u16(&mut c)?;
            let image_file_id = read_u16(&mut c)?;
            let duration = read_u16(&mut c)?;
            let frame_unk3 = read_u16(&mut c)?;
            let frame_unk4 = read_u16(&mut c)?;
            let frame_unk5 = read_u16(&mut c)?;
            let frame_unk6 = read_u8(&mut c)?;
            let frame_unk7 = read_u8(&mut c)?;
            let path_len = read_u32(&mut c)?;
            let mut path_bytes = vec![0u8; path_len as usize];
            c.read_exact(&mut path_bytes).map_err(|_| WapError::UnexpectedEof)?;
            let event_file_path = String::from_utf8(path_bytes).map_err(WapError::InvalidEncoding)?;

            frames.push(AniAnimationFrame {
                triggered_event_flag,
                unk0: frame_unk0,
                unk1: frame_unk1,
                unk2: frame_unk2,
                image_file_id,
                duration,
                unk3: frame_unk3,
                unk4: frame_unk4,
                unk5: frame_unk5,
                unk6: frame_unk6,
                unk7: frame_unk7,
                event_file_path,
            });
        }

        Ok(WapAni { signature, unk0, unk1, image_set_path, unk2, unk3, unk4, frames })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn build_test_ani() -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&ANI_SIGNATURE.to_le_bytes()); // signature
        data.extend_from_slice(&0u32.to_le_bytes()); // unk0
        data.extend_from_slice(&0u32.to_le_bytes()); // unk1
        data.extend_from_slice(&1u32.to_le_bytes()); // animationFramesCount = 1
        let path = b"IMAGES/LEVEL1";
        data.extend_from_slice(&(path.len() as u32).to_le_bytes()); // imageSetPathLength
        data.extend_from_slice(path);
        data.extend_from_slice(&0u32.to_le_bytes()); // unk2
        data.extend_from_slice(&0u32.to_le_bytes()); // unk3
        data.extend_from_slice(&0u32.to_le_bytes()); // unk4
        // Frame 1
        data.extend_from_slice(&0u16.to_le_bytes()); // triggeredEventFlag
        data.extend_from_slice(&0u16.to_le_bytes()); // unk0
        data.extend_from_slice(&0u16.to_le_bytes()); // unk1
        data.extend_from_slice(&0u16.to_le_bytes()); // unk2
        data.extend_from_slice(&5u16.to_le_bytes()); // imageFileId
        data.extend_from_slice(&100u16.to_le_bytes()); // duration
        data.extend_from_slice(&0u16.to_le_bytes()); // unk3
        data.extend_from_slice(&0u16.to_le_bytes()); // unk4
        data.extend_from_slice(&0u16.to_le_bytes()); // unk5
        data.push(0); // unk6
        data.push(0); // unk7
        let event_path = b"SOUNDS/HIT.WAV";
        data.extend_from_slice(&(event_path.len() as u32).to_le_bytes());
        data.extend_from_slice(event_path);
        data
    }

    #[test]
    fn test_parse_ani() {
        let data = build_test_ani();
        let ani = WapAni::parse(&data).expect("parse failed");
        assert_eq!(ani.image_set_path, "IMAGES/LEVEL1");
        assert_eq!(ani.frames.len(), 1);
        assert_eq!(ani.frames[0].image_file_id, 5);
        assert_eq!(ani.frames[0].duration, 100);
        assert_eq!(ani.frames[0].event_file_path, "SOUNDS/HIT.WAV");
    }
}
