use crate::error::WapError;
use std::io::{Cursor, Read, Seek, SeekFrom};

// WWD flags
pub const WAP_WWD_FLAG_USE_Z_COORDS: u32 = 1 << 0;
pub const WAP_WWD_FLAG_COMPRESS: u32 = 1 << 1;

// Plane flags
pub const WAP_PLANE_FLAG_MAIN_PLANE: u32 = 1 << 0;
pub const WAP_PLANE_FLAG_NO_DRAW: u32 = 1 << 1;
pub const WAP_PLANE_FLAG_X_WRAPPING: u32 = 1 << 2;
pub const WAP_PLANE_FLAG_Y_WRAPPING: u32 = 1 << 3;
pub const WAP_PLANE_FLAG_AUTO_TILE_SIZE: u32 = 1 << 4;

// Object add flags
pub const WAP_OBJECT_ADD_FLAG_DIFFICULT: u32 = 1 << 0;
pub const WAP_OBJECT_ADD_FLAG_EYE_CANDY: u32 = 1 << 1;
pub const WAP_OBJECT_ADD_FLAG_HIGH_DETAIL: u32 = 1 << 2;
pub const WAP_OBJECT_ADD_FLAG_MULTIPLAYER: u32 = 1 << 3;
pub const WAP_OBJECT_ADD_FLAG_EXTRA_MEMORY: u32 = 1 << 4;
pub const WAP_OBJECT_ADD_FLAG_FAST_CPU: u32 = 1 << 5;

// Object draw flags
pub const WAP_OBJECT_DRAW_FLAG_NO_DRAW: u32 = 1 << 0;
pub const WAP_OBJECT_DRAW_FLAG_MIRROR: u32 = 1 << 1;
pub const WAP_OBJECT_DRAW_FLAG_INVERT: u32 = 1 << 2;
pub const WAP_OBJECT_DRAW_FLAG_FLASH: u32 = 1 << 3;

// Object dynamic flags
pub const WAP_OBJECT_DYNAMIC_FLAG_NO_HIT: u32 = 1 << 0;
pub const WAP_OBJECT_DYNAMIC_FLAG_ALWAYS_ACTIVE: u32 = 1 << 1;
pub const WAP_OBJECT_DYNAMIC_FLAG_SAFE: u32 = 1 << 2;
pub const WAP_OBJECT_DYNAMIC_FLAG_AUTO_HIT_DAMAGE: u32 = 1 << 3;

// Object type flags
pub const WAP_OBJECT_TYPE_GENERIC: u32 = 1 << 0;
pub const WAP_OBJECT_TYPE_PLAYER: u32 = 1 << 1;
pub const WAP_OBJECT_TYPE_ENEMY: u32 = 1 << 2;
pub const WAP_OBJECT_TYPE_POWERUP: u32 = 1 << 3;
pub const WAP_OBJECT_TYPE_SHOT: u32 = 1 << 4;
pub const WAP_OBJECT_TYPE_PSHOT: u32 = 1 << 5;
pub const WAP_OBJECT_TYPE_ESHOT: u32 = 1 << 6;
pub const WAP_OBJECT_TYPE_SPECIAL: u32 = 1 << 7;

// Tile types
pub const WAP_TILE_TYPE_SINGLE: u32 = 1;
pub const WAP_TILE_TYPE_DOUBLE: u32 = 2;

// Tile attributes
pub const WAP_TILE_ATTRIBUTE_CLEAR: u32 = 0;
pub const WAP_TILE_ATTRIBUTE_SOLID: u32 = 1;
pub const WAP_TILE_ATTRIBUTE_GROUND: u32 = 2;
pub const WAP_TILE_ATTRIBUTE_CLIMB: u32 = 3;
pub const WAP_TILE_ATTRIBUTE_DEATH: u32 = 4;

#[derive(Debug, Clone, Default)]
pub struct WwdRect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// Describes collision/attribute properties for a single tile.
///
/// Fields named `reserved` are present in the binary format but
/// their purpose has not been reverse-engineered from the original WAP source.
#[derive(Debug, Clone)]
pub struct WwdTileDescription {
    pub tile_type: u32,
    /// Reserved field — present in binary format, purpose unknown.
    pub reserved: u32,
    pub width: u32,
    pub height: u32,
    pub inside_attrib: u32,
    pub outside_attrib: u32,
    pub rect: WwdRect,
}

#[derive(Debug, Clone)]
pub struct WwdObject {
    pub id: i32,
    pub x: i32,
    pub y: i32,
    pub z: i32,
    pub i: i32,
    pub add_flags: u32,
    pub dynamic_flags: u32,
    pub draw_flags: u32,
    pub user_flags: u32,
    pub score: i32,
    pub points: i32,
    pub powerup: i32,
    pub damage: i32,
    pub smarts: i32,
    pub health: i32,
    pub move_rect: WwdRect,
    pub hit_rect: WwdRect,
    pub attack_rect: WwdRect,
    pub clip_rect: WwdRect,
    pub user_rect1: WwdRect,
    pub user_rect2: WwdRect,
    pub user_value1: i32,
    pub user_value2: i32,
    pub user_value3: i32,
    pub user_value4: i32,
    pub user_value5: i32,
    pub user_value6: i32,
    pub user_value7: i32,
    pub user_value8: i32,
    pub min_x: i32,
    pub min_y: i32,
    pub max_x: i32,
    pub max_y: i32,
    pub speed_x: i32,
    pub speed_y: i32,
    pub tweak_x: i32,
    pub tweak_y: i32,
    pub counter: i32,
    pub speed: i32,
    pub width: i32,
    pub height: i32,
    pub direction: i32,
    pub face_dir: i32,
    pub time_delay: i32,
    pub frame_delay: i32,
    pub object_type: u32,
    pub hit_type_flags: u32,
    pub move_res_x: i32,
    pub move_res_y: i32,
    pub name: String,
    pub logic: String,
    pub image_set: String,
    pub sound: String,
}

#[derive(Debug, Clone)]
pub struct WwdPlane {
    pub name: String,
    pub flags: u32,
    pub pixel_width: u32,
    pub pixel_height: u32,
    pub tile_pixel_width: u32,
    pub tile_pixel_height: u32,
    pub tiles_on_axis_x: u32,
    pub tiles_on_axis_y: u32,
    pub movement_percent_x: i32,
    pub movement_percent_y: i32,
    pub fill_color: u32,
    pub coord_z: i32,
    pub tiles: Vec<i32>,
    pub image_sets: Vec<String>,
    pub objects: Vec<WwdObject>,
}

#[derive(Debug)]
pub struct WwdLevel {
    pub flags: u32,
    pub level_name: String,
    pub author: String,
    pub birth: String,
    pub rez_file: String,
    pub image_directory_path: String,
    pub rez_palette_path: String,
    pub start_x: i32,
    pub start_y: i32,
    pub launch_app: String,
    pub image_set1: String,
    pub image_set2: String,
    pub image_set3: String,
    pub image_set4: String,
    pub prefix1: String,
    pub prefix2: String,
    pub prefix3: String,
    pub prefix4: String,
    pub planes: Vec<WwdPlane>,
    pub tile_descriptions: Vec<WwdTileDescription>,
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

fn read_fixed_string(c: &mut Cursor<&[u8]>, len: usize) -> Result<String, WapError> {
    let mut buf = vec![0u8; len];
    c.read_exact(&mut buf).map_err(|_| WapError::UnexpectedEof)?;
    let end = buf.iter().position(|&b| b == 0).unwrap_or(len);
    String::from_utf8(buf[..end].to_vec()).map_err(WapError::InvalidEncoding)
}

fn read_length_prefixed_string(c: &mut Cursor<&[u8]>, len: u32) -> Result<String, WapError> {
    if len == 0 {
        return Ok(String::new());
    }
    let mut buf = vec![0u8; len as usize];
    c.read_exact(&mut buf).map_err(|_| WapError::UnexpectedEof)?;
    let end = buf.iter().position(|&b| b == 0).unwrap_or(len as usize);
    String::from_utf8(buf[..end].to_vec()).map_err(WapError::InvalidEncoding)
}

fn read_rect(c: &mut Cursor<&[u8]>) -> Result<WwdRect, WapError> {
    Ok(WwdRect {
        left: read_i32(c)?,
        top: read_i32(c)?,
        right: read_i32(c)?,
        bottom: read_i32(c)?,
    })
}

fn read_object(c: &mut Cursor<&[u8]>) -> Result<WwdObject, WapError> {
    let id = read_i32(c)?;
    let name_length = read_u32(c)?;
    let logic_length = read_u32(c)?;
    let image_set_length = read_u32(c)?;
    let sound_length = read_u32(c)?;
    let x = read_i32(c)?;
    let y = read_i32(c)?;
    let z = read_i32(c)?;
    let i = read_i32(c)?;
    let add_flags = read_u32(c)?;
    let dynamic_flags = read_u32(c)?;
    let draw_flags = read_u32(c)?;
    let user_flags = read_u32(c)?;
    let score = read_i32(c)?;
    let points = read_i32(c)?;
    let powerup = read_i32(c)?;
    let damage = read_i32(c)?;
    let smarts = read_i32(c)?;
    let health = read_i32(c)?;
    let move_rect = read_rect(c)?;
    let hit_rect = read_rect(c)?;
    let attack_rect = read_rect(c)?;
    let clip_rect = read_rect(c)?;
    let user_rect1 = read_rect(c)?;
    let user_rect2 = read_rect(c)?;
    let user_value1 = read_i32(c)?;
    let user_value2 = read_i32(c)?;
    let user_value3 = read_i32(c)?;
    let user_value4 = read_i32(c)?;
    let user_value5 = read_i32(c)?;
    let user_value6 = read_i32(c)?;
    let user_value7 = read_i32(c)?;
    let user_value8 = read_i32(c)?;
    let min_x = read_i32(c)?;
    let min_y = read_i32(c)?;
    let max_x = read_i32(c)?;
    let max_y = read_i32(c)?;
    let speed_x = read_i32(c)?;
    let speed_y = read_i32(c)?;
    let tweak_x = read_i32(c)?;
    let tweak_y = read_i32(c)?;
    let counter = read_i32(c)?;
    let speed = read_i32(c)?;
    let width = read_i32(c)?;
    let height = read_i32(c)?;
    let direction = read_i32(c)?;
    let face_dir = read_i32(c)?;
    let time_delay = read_i32(c)?;
    let frame_delay = read_i32(c)?;
    let object_type = read_u32(c)?;
    let hit_type_flags = read_u32(c)?;
    let move_res_x = read_i32(c)?;
    let move_res_y = read_i32(c)?;

    let name = read_length_prefixed_string(c, name_length)?;
    let logic = read_length_prefixed_string(c, logic_length)?;
    let image_set = read_length_prefixed_string(c, image_set_length)?;
    let sound = read_length_prefixed_string(c, sound_length)?;

    Ok(WwdObject {
        id, x, y, z, i, add_flags, dynamic_flags, draw_flags, user_flags,
        score, points, powerup, damage, smarts, health,
        move_rect, hit_rect, attack_rect, clip_rect, user_rect1, user_rect2,
        user_value1, user_value2, user_value3, user_value4,
        user_value5, user_value6, user_value7, user_value8,
        min_x, min_y, max_x, max_y,
        speed_x, speed_y, tweak_x, tweak_y,
        counter, speed, width, height,
        direction, face_dir, time_delay, frame_delay,
        object_type, hit_type_flags, move_res_x, move_res_y,
        name, logic, image_set, sound,
    })
}

impl WwdLevel {
    pub fn parse(data: &[u8]) -> Result<Self, WapError> {
        let mut c = Cursor::new(data);

        let _wwd_signature = read_u32(&mut c)?;
        let _null0 = read_u32(&mut c)?;
        let flags = read_u32(&mut c)?;
        let _null1 = read_u32(&mut c)?;
        let level_name = read_fixed_string(&mut c, 64)?;
        let author = read_fixed_string(&mut c, 64)?;
        let birth = read_fixed_string(&mut c, 64)?;
        let rez_file = read_fixed_string(&mut c, 256)?;
        let image_directory_path = read_fixed_string(&mut c, 128)?;
        let rez_palette_path = read_fixed_string(&mut c, 128)?;
        let start_x = read_i32(&mut c)?;
        let start_y = read_i32(&mut c)?;
        let _null2 = read_u32(&mut c)?;
        let num_planes = read_u32(&mut c)?;
        let planes_offset = read_u32(&mut c)?;
        let tile_descriptions_offset = read_u32(&mut c)?;
        let _main_block_length = read_u32(&mut c)?;
        let _checksum = read_u32(&mut c)?;
        let _null3 = read_u32(&mut c)?;
        let launch_app = read_fixed_string(&mut c, 128)?;
        let image_set1 = read_fixed_string(&mut c, 128)?;
        let image_set2 = read_fixed_string(&mut c, 128)?;
        let image_set3 = read_fixed_string(&mut c, 128)?;
        let image_set4 = read_fixed_string(&mut c, 128)?;
        let prefix1 = read_fixed_string(&mut c, 32)?;
        let prefix2 = read_fixed_string(&mut c, 32)?;
        let prefix3 = read_fixed_string(&mut c, 32)?;
        let prefix4 = read_fixed_string(&mut c, 32)?;

        // Parse tile descriptions
        let mut tile_descriptions = Vec::new();
        if tile_descriptions_offset > 0 {
            c.seek(SeekFrom::Start(tile_descriptions_offset as u64))
                .map_err(|_| WapError::UnexpectedEof)?;
            let stop = if planes_offset > tile_descriptions_offset {
                planes_offset as u64
            } else {
                data.len() as u64
            };
            while c.position() + 32 <= stop {
                let tile_type = read_u32(&mut c)?;
                let reserved = read_u32(&mut c)?;
                let width = read_u32(&mut c)?;
                let height = read_u32(&mut c)?;
                let inside_attrib = read_u32(&mut c)?;
                let outside_attrib = read_u32(&mut c)?;
                let rect = read_rect(&mut c)?;
                tile_descriptions.push(WwdTileDescription {
                    tile_type, reserved, width, height, inside_attrib, outside_attrib, rect,
                });
            }
        }

        // Parse planes
        let mut planes = Vec::new();
        if planes_offset > 0 && num_planes > 0 {
            c.seek(SeekFrom::Start(planes_offset as u64))
                .map_err(|_| WapError::UnexpectedEof)?;

            for _ in 0..num_planes {
                let _signature = read_u32(&mut c)?;
                let _null0 = read_u32(&mut c)?;
                let plane_flags = read_u32(&mut c)?;
                let _null1 = read_u32(&mut c)?;
                let name = read_fixed_string(&mut c, 64)?;
                let pixel_width = read_u32(&mut c)?;
                let pixel_height = read_u32(&mut c)?;
                let tile_pixel_width = read_u32(&mut c)?;
                let tile_pixel_height = read_u32(&mut c)?;
                let tiles_on_axis_x = read_u32(&mut c)?;
                let tiles_on_axis_y = read_u32(&mut c)?;
                let _null2 = read_u32(&mut c)?;
                let _null3 = read_u32(&mut c)?;
                let movement_percent_x = read_i32(&mut c)?;
                let movement_percent_y = read_i32(&mut c)?;
                let fill_color = read_u32(&mut c)?;
                let image_sets_count = read_u32(&mut c)?;
                let objects_count = read_u32(&mut c)?;
                let tiles_offset = read_u32(&mut c)?;
                let image_sets_offset = read_u32(&mut c)?;
                let objects_offset = read_u32(&mut c)?;
                let coord_z = read_i32(&mut c)?;
                let _null4 = read_u32(&mut c)?;
                let _null5 = read_u32(&mut c)?;
                let _null6 = read_u32(&mut c)?;

                // Read tiles
                let tile_count = (tiles_on_axis_x * tiles_on_axis_y) as usize;
                let mut tiles = Vec::with_capacity(tile_count);
                if tiles_offset > 0 {
                    c.seek(SeekFrom::Start(tiles_offset as u64))
                        .map_err(|_| WapError::UnexpectedEof)?;
                    for _ in 0..tile_count {
                        tiles.push(read_i32(&mut c)?);
                    }
                }

                // Read image sets
                let mut image_sets = Vec::with_capacity(image_sets_count as usize);
                if image_sets_offset > 0 {
                    c.seek(SeekFrom::Start(image_sets_offset as u64))
                        .map_err(|_| WapError::UnexpectedEof)?;
                    for _ in 0..image_sets_count {
                        let len = read_u32(&mut c)?;
                        let s = read_length_prefixed_string(&mut c, len)?;
                        image_sets.push(s);
                    }
                }

                // Read objects
                let mut objects = Vec::with_capacity(objects_count as usize);
                if objects_offset > 0 {
                    c.seek(SeekFrom::Start(objects_offset as u64))
                        .map_err(|_| WapError::UnexpectedEof)?;
                    for _ in 0..objects_count {
                        objects.push(read_object(&mut c)?);
                    }
                }

                planes.push(WwdPlane {
                    name,
                    flags: plane_flags,
                    pixel_width,
                    pixel_height,
                    tile_pixel_width,
                    tile_pixel_height,
                    tiles_on_axis_x,
                    tiles_on_axis_y,
                    movement_percent_x,
                    movement_percent_y,
                    fill_color,
                    coord_z,
                    tiles,
                    image_sets,
                    objects,
                });
            }
        }

        Ok(WwdLevel {
            flags,
            level_name,
            author,
            birth,
            rez_file,
            image_directory_path,
            rez_palette_path,
            start_x,
            start_y,
            launch_app,
            image_set1,
            image_set2,
            image_set3,
            image_set4,
            prefix1,
            prefix2,
            prefix3,
            prefix4,
            planes,
            tile_descriptions,
        })
    }

    pub fn load_from_file(path: &str) -> Result<Self, WapError> {
        let data = std::fs::read(path)?;
        Self::parse(&data)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_wwd_header() -> Vec<u8> {
        let mut data = Vec::new();
        // wwdSignature (4), null0 (4), flags (4), null1 (4) = 16
        data.extend_from_slice(&1u32.to_le_bytes()); // signature
        data.extend_from_slice(&0u32.to_le_bytes()); // null0
        data.extend_from_slice(&0u32.to_le_bytes()); // flags
        data.extend_from_slice(&0u32.to_le_bytes()); // null1
        // levelName (64)
        let mut name = b"TestLevel".to_vec();
        name.resize(64, 0);
        data.extend_from_slice(&name);
        // author (64)
        let mut author = b"TestAuthor".to_vec();
        author.resize(64, 0);
        data.extend_from_slice(&author);
        // birth (64)
        data.extend_from_slice(&[0u8; 64]);
        // rezFile (256)
        data.extend_from_slice(&[0u8; 256]);
        // imageDirectoryPath (128)
        data.extend_from_slice(&[0u8; 128]);
        // rezPalettePath (128)
        data.extend_from_slice(&[0u8; 128]);
        // startX, startY (4 each)
        data.extend_from_slice(&100i32.to_le_bytes());
        data.extend_from_slice(&200i32.to_le_bytes());
        // null2, numPlanes, planesOffset, tileDescriptionsOffset
        data.extend_from_slice(&0u32.to_le_bytes()); // null2
        data.extend_from_slice(&0u32.to_le_bytes()); // numPlanes
        data.extend_from_slice(&0u32.to_le_bytes()); // planesOffset
        data.extend_from_slice(&0u32.to_le_bytes()); // tileDescriptionsOffset
        // mainBlockLength, checksum, null3
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        data.extend_from_slice(&0u32.to_le_bytes());
        // launchApp (128)
        data.extend_from_slice(&[0u8; 128]);
        // imageSet1..4 (128 each)
        data.extend_from_slice(&[0u8; 512]);
        // prefix1..4 (32 each)
        data.extend_from_slice(&[0u8; 128]);
        data
    }

    #[test]
    fn test_parse_wwd_header() {
        let data = make_wwd_header();
        let level = WwdLevel::parse(&data).expect("parse failed");
        assert_eq!(level.level_name, "TestLevel");
        assert_eq!(level.author, "TestAuthor");
        assert_eq!(level.start_x, 100);
        assert_eq!(level.start_y, 200);
        assert!(level.planes.is_empty());
    }
}
