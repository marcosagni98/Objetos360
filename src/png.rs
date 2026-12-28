use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::Path;

/// Writes an 8-bit RGBA pixel buffer to a standard PNG file using uncompressed DEFLATE blocks.
pub fn write_rgba_png(path: &Path, width: usize, height: usize, rgba: &[u8]) -> io::Result<()> {
    let expected_len = width
        .checked_mul(height)
        .and_then(|px| px.checked_mul(4))
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "Image dimensions overflow"))?;
    if rgba.len() != expected_len || width == 0 || height == 0 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "RGBA buffer length does not match image dimensions",
        ));
    }

    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let file = File::create(path)?;
    let mut out = BufWriter::new(file);

    out.write_all(&[137, 80, 78, 71, 13, 10, 26, 10])?;

    let mut ihdr = [0u8; 13];
    ihdr[0..4].copy_from_slice(&(width as u32).to_be_bytes());
    ihdr[4..8].copy_from_slice(&(height as u32).to_be_bytes());
    ihdr[8] = 8; // Bit depth
    ihdr[9] = 6; // Color type: RGBA
    ihdr[10] = 0; // Compression method
    ihdr[11] = 0; // Filter method
    ihdr[12] = 0; // Interlace method
    write_chunk(&mut out, b"IHDR", &ihdr)?;

    let row_bytes = width * 4;
    let mut raw_scanlines = Vec::with_capacity(height * (row_bytes + 1));
    for y in 0..height {
        raw_scanlines.push(0); // Filter type 0 (None)
        let start = y * row_bytes;
        raw_scanlines.extend_from_slice(&rgba[start..start + row_bytes]);
    }

    let zlib_stream = encode_stored_zlib(&raw_scanlines);
    write_chunk(&mut out, b"IDAT", &zlib_stream)?;
    write_chunk(&mut out, b"IEND", &[])?;
    out.flush()
}

/// Wraps raw uncompressed scanline bytes in a valid zlib stream using stored DEFLATE blocks.
fn encode_stored_zlib(data: &[u8]) -> Vec<u8> {
    const MAX_BLOCK: usize = 65_535;
    let block_count = data.len().div_ceil(MAX_BLOCK).max(1);
    let mut out = Vec::with_capacity(2 + data.len() + block_count * 5 + 4);

    // Standard zlib header (CMF=0x78 deflate 32K, FLG=0x01 no dict, (0x7801 % 31 == 0)).
    out.push(0x78);
    out.push(0x01);

    if data.is_empty() {
        out.push(0x01);
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(!0u16).to_le_bytes());
    } else {
        let mut offset = 0usize;
        while offset < data.len() {
            let chunk_len = (data.len() - offset).min(MAX_BLOCK);
            let is_final = if offset + chunk_len >= data.len() { 1u8 } else { 0u8 };
            let len_u16 = chunk_len as u16;
            let nlen_u16 = !len_u16;

            out.push(is_final);
            out.extend_from_slice(&len_u16.to_le_bytes());
            out.extend_from_slice(&nlen_u16.to_le_bytes());
            out.extend_from_slice(&data[offset..offset + chunk_len]);
            offset += chunk_len;
        }
    }

    let adler = adler32(data);
    out.extend_from_slice(&adler.to_be_bytes());
    out
}

/// Writes a single PNG chunk with length prefix, 4-byte type tag, payload, and CRC-32 checksum.
fn write_chunk(out: &mut impl Write, tag: &[u8; 4], data: &[u8]) -> io::Result<()> {
    out.write_all(&(data.len() as u32).to_be_bytes())?;
    out.write_all(tag)?;
    out.write_all(data)?;
    let crc = crc32_chunk(tag, data);
    out.write_all(&crc.to_be_bytes())
}

/// Computes the IEEE 802.3 CRC-32 over a PNG chunk type tag followed by its payload.
fn crc32_chunk(tag: &[u8; 4], data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFF_u32;
    for &b in tag.iter().chain(data.iter()) {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Computes the Adler-32 checksum required at the tail of a zlib stream.
fn adler32(data: &[u8]) -> u32 {
    const MOD_ADLER: u32 = 65_521;
    let mut s1 = 1u32;
    let mut s2 = 0u32;
    for &b in data {
        s1 = (s1 + b as u32) % MOD_ADLER;
        s2 = (s2 + s1) % MOD_ADLER;
    }
    (s2 << 16) | s1
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    /// Verifies that the zero-dependency PNG encoder writes a valid PNG signature and chunks.
    #[test]
    fn writes_valid_png_signature_and_chunks() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("generador360_png_test_{}.png", nanos));

        let rgba = vec![
            255, 0, 0, 255, 0, 255, 0, 255,
            0, 0, 255, 255, 255, 255, 255, 128,
        ];
        write_rgba_png(&path, 2, 2, &rgba).unwrap();
        let bytes = std::fs::read(&path).unwrap();

        assert_eq!(&bytes[0..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
        assert_eq!(&bytes[12..16], b"IHDR");
        assert!(bytes.ends_with(b"IEND\xAE\x42\x60\x82"));

        let _ = std::fs::remove_file(&path);
    }
}
