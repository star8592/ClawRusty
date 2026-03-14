use crate::error::WapError;
use std::collections::HashMap;
use std::io::{Cursor, Read, Seek, SeekFrom};

/// A file entry within a REZ archive.
#[derive(Debug, Clone)]
pub struct RezFile {
    /// Full path within the archive (e.g. "SOUNDS/LEVEL1/MUSIC.WAV")
    pub path: String,
    /// File name without extension
    pub name: String,
    /// File extension (up to 4 chars)
    pub extension: String,
    /// Size of the file data in bytes
    pub size: u32,
    /// Offset of file data within the archive bytes
    pub offset: u32,
    /// Modification date/time
    pub date_and_time: u32,
    /// File ID
    pub file_id: u32,
}

/// Parsed REZ archive (virtual filesystem).
pub struct RezArchive {
    /// All files indexed by their full uppercase path
    files: HashMap<String, RezFile>,
    /// Archive header text
    pub header: String,
    /// Archive version
    pub version: u32,
}

impl RezArchive {
    /// Load a REZ archive from a file on disk.
    pub fn load_from_file(path: &str) -> Result<(Self, Vec<u8>), WapError> {
        let data = std::fs::read(path)?;
        let archive = Self::load_from_data(&data)?;
        Ok((archive, data))
    }

    /// Parse a REZ archive from raw bytes.
    pub fn load_from_data(data: &[u8]) -> Result<Self, WapError> {
        if data.len() < 143 {
            return Err(WapError::UnexpectedEof);
        }
        let header_bytes = &data[0..127];
        let header = String::from_utf8_lossy(header_bytes)
            .trim_end_matches('\0')
            .to_string();

        let version = u32::from_le_bytes(data[127..131].try_into().unwrap());
        let dir_offset = u32::from_le_bytes(data[131..135].try_into().unwrap()) as usize;
        let _dir_size = u32::from_le_bytes(data[135..139].try_into().unwrap());
        let _dir_time = u32::from_le_bytes(data[139..143].try_into().unwrap());

        let mut files = HashMap::new();
        let mut cursor = Cursor::new(data);
        parse_directory(&mut cursor, dir_offset, "", &mut files)?;

        Ok(RezArchive { files, header, version })
    }

    /// Get a file entry by its full path (case-insensitive).
    pub fn get_file(&self, path: &str) -> Option<&RezFile> {
        self.files.get(&path.to_uppercase())
    }

    /// Get the raw bytes of a file given the original archive data (zero-copy).
    pub fn get_file_data<'a>(&self, path: &str, data: &'a [u8]) -> Option<&'a [u8]> {
        let file = self.get_file(path)?;
        let start = file.offset as usize;
        let end = start + file.size as usize;
        data.get(start..end)
    }

    /// List all file paths in the archive.
    pub fn list_files(&self) -> Vec<&str> {
        let mut paths: Vec<&str> = self.files.keys().map(|s| s.as_str()).collect();
        paths.sort();
        paths
    }

    /// Number of files in the archive.
    pub fn file_count(&self) -> usize {
        self.files.len()
    }
}

fn read_u32(cursor: &mut Cursor<&[u8]>) -> Result<u32, WapError> {
    let mut buf = [0u8; 4];
    cursor.read_exact(&mut buf).map_err(|_| WapError::UnexpectedEof)?;
    Ok(u32::from_le_bytes(buf))
}

fn read_u8(cursor: &mut Cursor<&[u8]>) -> Result<u8, WapError> {
    let mut buf = [0u8; 1];
    cursor.read_exact(&mut buf).map_err(|_| WapError::UnexpectedEof)?;
    Ok(buf[0])
}

fn read_cstring(cursor: &mut Cursor<&[u8]>) -> Result<String, WapError> {
    let mut bytes = Vec::new();
    loop {
        let b = read_u8(cursor)?;
        if b == 0 {
            break;
        }
        bytes.push(b);
    }
    String::from_utf8(bytes).map_err(WapError::InvalidEncoding)
}

fn parse_directory(
    cursor: &mut Cursor<&[u8]>,
    offset: usize,
    parent_path: &str,
    files: &mut HashMap<String, RezFile>,
) -> Result<(), WapError> {
    if offset == 0 {
        return Ok(());
    }

    let mut current_offset = offset;
    loop {
        cursor.seek(SeekFrom::Start(current_offset as u64))
            .map_err(|_| WapError::UnexpectedEof)?;

        let next_offset = read_u32(cursor)? as usize;
        let time = read_u32(cursor)?;
        let data_offset = read_u32(cursor)?;
        let data_size = read_u32(cursor)?;
        let entry_type = read_u8(cursor)?;
        let file_id = read_u32(cursor)?;
        let name = read_cstring(cursor)?;

        match entry_type {
            0 => {
                // Directory
                let dir_path = if parent_path.is_empty() {
                    name.to_uppercase()
                } else {
                    format!("{}/{}", parent_path, name.to_uppercase())
                };
                parse_directory(cursor, data_offset as usize, &dir_path, files)?;
            }
            1 => {
                // File
                let extension = read_cstring(cursor)?;
                let full_path = if parent_path.is_empty() {
                    format!("{}.{}", name.to_uppercase(), extension.to_uppercase())
                } else {
                    format!("{}/{}.{}", parent_path, name.to_uppercase(), extension.to_uppercase())
                };
                files.insert(
                    full_path.clone(),
                    RezFile {
                        path: full_path,
                        name: name.clone(),
                        extension,
                        size: data_size,
                        offset: data_offset,
                        date_and_time: time,
                        file_id,
                    },
                );
            }
            _ => {
                return Err(WapError::InvalidFormat(
                    format!("Unknown directory entry type: {}", entry_type),
                ));
            }
        }

        if next_offset == 0 {
            break;
        }
        current_offset = next_offset;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_cstring(s: &str) -> Vec<u8> {
        let mut v = s.as_bytes().to_vec();
        v.push(0);
        v
    }

    fn make_u32_le(v: u32) -> [u8; 4] {
        v.to_le_bytes()
    }

    /// Build a minimal REZ archive in memory for testing.
    fn build_test_rez() -> Vec<u8> {
        let file_data = b"HELLO_WORLD";
        let file_data_offset: u32 = 200;

        // Build the single file directory entry
        let mut dir_entry: Vec<u8> = Vec::new();
        dir_entry.extend_from_slice(&make_u32_le(0));                    // nextOffset = 0 (last)
        dir_entry.extend_from_slice(&make_u32_le(12345));                 // time
        dir_entry.extend_from_slice(&make_u32_le(file_data_offset));      // dataOffset
        dir_entry.extend_from_slice(&make_u32_le(file_data.len() as u32)); // dataSize
        dir_entry.push(1);                                                 // type = file
        dir_entry.extend_from_slice(&make_u32_le(42));                    // fileId
        dir_entry.extend_from_slice(&make_cstring("TESTFILE"));           // name
        dir_entry.extend_from_slice(&make_cstring("WAV"));                // extension

        let dir_offset: u32 = 143;

        let mut data: Vec<u8> = Vec::new();
        // Header (127 bytes)
        let header = b"Test REZ archive\0";
        data.extend_from_slice(header);
        data.resize(127, 0);
        // Version
        data.extend_from_slice(&make_u32_le(1));
        // dirOffset
        data.extend_from_slice(&make_u32_le(dir_offset));
        // dirSize
        data.extend_from_slice(&make_u32_le(dir_entry.len() as u32));
        // dirTime
        data.extend_from_slice(&make_u32_le(0));
        // dir entry
        data.extend_from_slice(&dir_entry);
        // pad to file_data_offset
        data.resize(file_data_offset as usize, 0);
        // file data
        data.extend_from_slice(file_data);

        data
    }

    #[test]
    fn test_parse_rez() {
        let data = build_test_rez();
        let archive = RezArchive::load_from_data(&data).expect("parse failed");
        assert_eq!(archive.version, 1);
        assert_eq!(archive.file_count(), 1);
        let file = archive.get_file("TESTFILE.WAV").expect("file not found");
        assert_eq!(file.name, "TESTFILE");
        assert_eq!(file.extension, "WAV");
        assert_eq!(file.file_id, 42);
    }

    #[test]
    fn test_get_file_data() {
        let data = build_test_rez();
        let archive = RezArchive::load_from_data(&data).expect("parse failed");
        let bytes = archive.get_file_data("TESTFILE.WAV", &data).expect("data not found");
        assert_eq!(bytes, b"HELLO_WORLD");
    }
}
