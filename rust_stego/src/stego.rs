use crate::cipher;
use image::{GenericImageView, ImageBuffer, Rgba};
use std::fs;
use std::path::Path;

const MAGIC: &[u8; 4] = b"RST2";

pub struct ExtractedPayload {
    pub filename: String,
    pub data: Vec<u8>,
}

pub fn hide_file(
    cover_path: &Path,
    output_path: &Path,
    secret_file: &Path,
    password: &str,
) -> Result<usize, String> {
    let raw_data = fs::read(secret_file).map_err(|e| format!("Failed to read secret file: {}", e))?;
    let filename = secret_file
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("secret.bin");

    hide_payload(cover_path, output_path, filename, &raw_data, password)
}

pub fn hide_text(
    cover_path: &Path,
    output_path: &Path,
    text: &str,
    password: &str,
) -> Result<usize, String> {
    hide_payload(cover_path, output_path, "message.txt", text.as_bytes(), password)
}

fn hide_payload(
    cover_path: &Path,
    output_path: &Path,
    filename: &str,
    raw_data: &[u8],
    password: &str,
) -> Result<usize, String> {
    let img = image::open(cover_path).map_err(|e| format!("Failed to open cover PNG: {}", e))?;
    let (width, height) = img.dimensions();
    let mut rgba = img.to_rgba8();

    // Inner envelope: [name_len: u16] + [filename bytes] + [raw_data bytes]
    let name_bytes = filename.as_bytes();
    let name_len = name_bytes.len().min(u16::MAX as usize) as u16;
    let mut inner = Vec::with_capacity(2 + name_bytes.len() + raw_data.len());
    inner.extend_from_slice(&name_len.to_le_bytes());
    inner.extend_from_slice(&name_bytes[..name_len as usize]);
    inner.extend_from_slice(raw_data);

    let encrypted = cipher::xor_crypt(&inner, password);
    let total_len = encrypted.len() as u32;

    // Outer frame: [MAGIC "RST2" (4B)] + [encrypted_len (4B)] + [encrypted envelope]
    let mut frame = Vec::with_capacity(8 + encrypted.len());
    frame.extend_from_slice(MAGIC);
    frame.extend_from_slice(&total_len.to_le_bytes());
    frame.extend_from_slice(&encrypted);

    let capacity_bytes = ((width as usize) * (height as usize) * 3) / 8;
    if frame.len() > capacity_bytes {
        return Err(format!(
            "Payload ({} bytes) exceeds image capacity ({} bytes). Use a larger PNG!",
            frame.len(),
            capacity_bytes
        ));
    }

    let mut bits = Vec::with_capacity(frame.len() * 8);
    for byte in &frame {
        for bit_idx in (0..8).rev() {
            bits.push((byte >> bit_idx) & 1);
        }
    }

    let mut bit_cursor = 0;
    'outer: for y in 0..height {
        for x in 0..width {
            let pixel = rgba.get_pixel_mut(x, y);
            for ch in 0..3 {
                if bit_cursor >= bits.len() {
                    break 'outer;
                }
                pixel[ch] = (pixel[ch] & 0xFE) | bits[bit_cursor];
                bit_cursor += 1;
            }
        }
    }

    let out_img: ImageBuffer<Rgba<u8>, Vec<u8>> = rgba;
    out_img
        .save(output_path)
        .map_err(|e| format!("Failed to save output PNG: {}", e))?;

    Ok(frame.len())
}

pub fn reveal_payload(stego_path: &Path, password: &str) -> Result<ExtractedPayload, String> {
    let img = image::open(stego_path).map_err(|e| format!("Failed to open image: {}", e))?;
    let (width, height) = img.dimensions();
    let rgba = img.to_rgba8();

    let mut bits = Vec::with_capacity((width as usize) * (height as usize) * 3);
    for y in 0..height {
        for x in 0..width {
            let pixel = rgba.get_pixel(x, y);
            for ch in 0..3 {
                bits.push(pixel[ch] & 1);
            }
        }
    }

    let read_byte = |byte_index: usize| -> Option<u8> {
        let start = byte_index * 8;
        if start + 8 > bits.len() {
            return None;
        }
        let mut val = 0u8;
        for i in 0..8 {
            val = (val << 1) | bits[start + i];
        }
        Some(val)
    };

    let mut magic = [0u8; 4];
    for i in 0..4 {
        magic[i] = read_byte(i).ok_or("Image too small.")?;
    }
    if &magic != MAGIC {
        return Err("No hidden RUST_STEGO v2 data found in this image.".into());
    }

    let mut len_bytes = [0u8; 4];
    for i in 0..4 {
        len_bytes[i] = read_byte(4 + i).ok_or("Corrupted header.")?;
    }
    let enc_len = u32::from_le_bytes(len_bytes) as usize;

    let mut encrypted = Vec::with_capacity(enc_len);
    for i in 0..enc_len {
        encrypted.push(read_byte(8 + i).ok_or("Unexpected end of image data.")?);
    }

    let decrypted = cipher::xor_crypt(&encrypted, password);
    if decrypted.len() < 2 {
        return Err("Decryption failed: Wrong password or corrupted data.".into());
    }

    let name_len = u16::from_le_bytes([decrypted[0], decrypted[1]]) as usize;
    if decrypted.len() < 2 + name_len {
        return Err("Decryption failed: Wrong password.".into());
    }

    let filename = String::from_utf8(decrypted[2..2 + name_len].to_vec())
        .map_err(|_| "Decryption failed: Wrong password.")?;
    let data = decrypted[2 + name_len..].to_vec();

    Ok(ExtractedPayload { filename, data })
}
