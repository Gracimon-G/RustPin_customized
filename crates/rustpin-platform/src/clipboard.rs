use std::mem::size_of;
use std::ptr::copy_nonoverlapping;

use rustpin_core::{CapturedFrame, PhysicalRect};
use windows::core::w;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::Graphics::Gdi::{
    BITMAPINFOHEADER, BITMAPV5HEADER, BI_BITFIELDS, BI_RGB, LCS_GM_IMAGES,
};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock, GMEM_MOVEABLE,
};

use crate::error::PlatformError;

const CF_DIB: u32 = 8;
const CF_UNICODETEXT: u32 = 13;
const CF_DIBV5: u32 = 17;
const LCS_SRGB: u32 = 0x7352_4742;

#[derive(Debug, Clone)]
pub enum ClipboardContent {
    Image(CapturedFrame),
    Text(String),
}

struct ClipboardGuard;

impl ClipboardGuard {
    fn open() -> Result<Self, PlatformError> {
        let mut last_err = None;
        for attempt in 0..10 {
            match unsafe { OpenClipboard(HWND::default()) } {
                Ok(()) => return Ok(Self),
                Err(err) => {
                    last_err = Some(err);
                    if attempt + 1 < 10 {
                        std::thread::sleep(std::time::Duration::from_millis(10));
                    }
                }
            }
        }
        let msg = last_err
            .map(|e| e.to_string())
            .unwrap_or_else(|| "unknown error".into());
        Err(PlatformError::Clipboard(format!("OpenClipboard: {msg}")))
    }
}

impl Drop for ClipboardGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseClipboard();
        }
    }
}

/// 单次剪贴板事务同时写入 CF_DIBV5（兼容传统软件）与 PNG（保留透明通道）。
pub fn write_image_to_clipboard(frame: &CapturedFrame) -> Result<(), PlatformError> {
    let dibv5 = build_dibv5_bytes(frame);
    let png_bytes = frame.encode_png()?;
    let png_format = unsafe { RegisterClipboardFormatW(w!("PNG")) };

    let _guard = ClipboardGuard::open()?;
    unsafe {
        EmptyClipboard().map_err(|e| PlatformError::Clipboard(format!("EmptyClipboard: {e}")))?;
    }

    set_clipboard_bytes(CF_DIBV5, &dibv5)?;
    if png_format != 0 {
        set_clipboard_bytes(png_format, &png_bytes)?;
    }

    Ok(())
}

pub fn write_text_to_clipboard(text: &str) -> Result<(), PlatformError> {
    let mut wide: Vec<u16> = text.encode_utf16().collect();
    wide.push(0);
    let bytes = unsafe { std::slice::from_raw_parts(wide.as_ptr() as *const u8, wide.len() * 2) };

    let _guard = ClipboardGuard::open()?;
    unsafe {
        EmptyClipboard().map_err(|e| PlatformError::Clipboard(format!("EmptyClipboard: {e}")))?;
    }
    set_clipboard_bytes(CF_UNICODETEXT, bytes)
}

/// 读取剪贴板内容（优先位图，其次 Unicode 文本），用于一键贴图。
pub fn read_clipboard_content() -> Result<Option<ClipboardContent>, PlatformError> {
    let _guard = ClipboardGuard::open()?;

    if unsafe { IsClipboardFormatAvailable(CF_DIBV5) }.is_ok() {
        if let Some(frame) = read_dib_format(CF_DIBV5) {
            return Ok(Some(ClipboardContent::Image(frame)));
        }
    }
    if unsafe { IsClipboardFormatAvailable(CF_DIB) }.is_ok() {
        if let Some(frame) = read_dib_format(CF_DIB) {
            return Ok(Some(ClipboardContent::Image(frame)));
        }
    }
    if unsafe { IsClipboardFormatAvailable(CF_UNICODETEXT) }.is_ok() {
        if let Some(text) = read_unicode_text() {
            if !text.trim().is_empty() {
                return Ok(Some(ClipboardContent::Text(text)));
            }
        }
    }

    Ok(None)
}

fn read_unicode_text() -> Option<String> {
    unsafe {
        let handle = GetClipboardData(CF_UNICODETEXT).ok()?;
        let hmem = HGLOBAL(handle.0);
        let size = GlobalSize(hmem);
        if size < 2 {
            return None;
        }
        let ptr = GlobalLock(hmem) as *const u16;
        if ptr.is_null() {
            return None;
        }
        let slice = std::slice::from_raw_parts(ptr, size / 2);
        let len = slice.iter().position(|&c| c == 0).unwrap_or(slice.len());
        let text = String::from_utf16_lossy(&slice[..len]);
        let _ = GlobalUnlock(hmem);
        Some(text)
    }
}

fn read_dib_format(format: u32) -> Option<CapturedFrame> {
    unsafe {
        let handle = GetClipboardData(format).ok()?;
        let hmem = HGLOBAL(handle.0);
        let total_size = GlobalSize(hmem);
        if total_size < size_of::<BITMAPINFOHEADER>() {
            return None;
        }
        let ptr = GlobalLock(hmem) as *const u8;
        if ptr.is_null() {
            return None;
        }
        let result = parse_dib_bytes(std::slice::from_raw_parts(ptr, total_size));
        let _ = GlobalUnlock(hmem);
        result
    }
}

#[derive(Debug, Clone, Copy)]
struct ChannelMask {
    mask: u32,
    shift: u32,
    bits: u32,
}

impl ChannelMask {
    fn from_mask(mask: u32) -> Option<Self> {
        if mask == 0 {
            return None;
        }
        let shift = mask.trailing_zeros();
        let shifted = mask >> shift;
        let bits = shifted.trailing_ones();
        if bits == 0 || (shifted >> bits) != 0 {
            return None;
        }
        Some(Self { mask, shift, bits })
    }

    #[inline]
    fn extract(self, pixel: u32) -> u8 {
        let raw = (pixel & self.mask) >> self.shift;
        if self.bits == 8 {
            raw as u8
        } else if self.bits > 8 {
            (raw >> (self.bits - 8)) as u8
        } else {
            let max = (1u32 << self.bits) - 1;
            ((raw * 255 + max / 2) / max) as u8
        }
    }
}

fn parse_dib_bytes(bytes: &[u8]) -> Option<CapturedFrame> {
    if bytes.len() < size_of::<BITMAPINFOHEADER>() {
        return None;
    }
    let header = unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const BITMAPINFOHEADER) };
    let header_size = header.biSize as usize;
    if header_size < size_of::<BITMAPINFOHEADER>() || header_size > bytes.len() {
        return None;
    }
    let width = header.biWidth;
    let height = header.biHeight.unsigned_abs() as usize;
    if width <= 0 || height == 0 || width > 16384 || height > 16384 {
        return None;
    }
    let width = width as usize;
    let bpp = header.biBitCount;
    if bpp != 16 && bpp != 24 && bpp != 32 {
        return None;
    }
    if header.biCompression != BI_RGB.0 && header.biCompression != BI_BITFIELDS.0 {
        return None;
    }
    let top_down = header.biHeight < 0;

    let mut pixel_offset = header_size;
    let bitfield_masks = if header.biCompression == BI_BITFIELDS.0 {
        // BITMAPINFOHEADER(40B) 后紧跟 3 个 u32 掩码；V3/V4/V5 头在偏移 40..52 内直接包含掩码。
        if bytes.len() < 52 {
            return None;
        }
        if header_size == size_of::<BITMAPINFOHEADER>() {
            pixel_offset += 12;
        } else if header.biClrUsed > 0 {
            pixel_offset = pixel_offset.checked_add((header.biClrUsed as usize).checked_mul(4)?)?;
        }
        let r = ChannelMask::from_mask(u32::from_le_bytes(bytes[40..44].try_into().ok()?))?;
        let g = ChannelMask::from_mask(u32::from_le_bytes(bytes[44..48].try_into().ok()?))?;
        let b = ChannelMask::from_mask(u32::from_le_bytes(bytes[48..52].try_into().ok()?))?;
        Some((r, g, b))
    } else {
        if header.biClrUsed > 0 {
            pixel_offset = pixel_offset.checked_add((header.biClrUsed as usize).checked_mul(4)?)?;
        }
        if bpp == 16 {
            Some((
                ChannelMask::from_mask(0x7C00)?,
                ChannelMask::from_mask(0x03E0)?,
                ChannelMask::from_mask(0x001F)?,
            ))
        } else {
            None
        }
    };

    let src_stride = (width.checked_mul(bpp as usize)?)
        .div_ceil(32)
        .checked_mul(4)?;
    let pixel_bytes_needed = src_stride.checked_mul(height)?;
    if pixel_offset.checked_add(pixel_bytes_needed)? > bytes.len() {
        return None;
    }
    let pixels = &bytes[pixel_offset..];
    let mut bgra = vec![0u8; width * height * 4];

    for y in 0..height {
        let src_row = if top_down { y } else { height - 1 - y };
        let src = &pixels[src_row * src_stride..src_row * src_stride + width * (bpp as usize / 8)];
        let dst = &mut bgra[y * width * 4..(y + 1) * width * 4];

        match bpp {
            32 => {
                if let Some((rm, gm, bm)) = bitfield_masks {
                    for (s, d) in src
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(dst.as_chunks_mut::<4>().0.iter_mut())
                    {
                        let px = u32::from_le_bytes([s[0], s[1], s[2], s[3]]);
                        *d = [bm.extract(px), gm.extract(px), rm.extract(px), 255];
                    }
                } else {
                    for (s, d) in src
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .zip(dst.as_chunks_mut::<4>().0.iter_mut())
                    {
                        *d = [s[0], s[1], s[2], 255];
                    }
                }
            }
            24 => {
                for (s, d) in src
                    .as_chunks::<3>()
                    .0
                    .iter()
                    .zip(dst.as_chunks_mut::<4>().0.iter_mut())
                {
                    *d = [s[0], s[1], s[2], 255];
                }
            }
            16 => {
                let (rm, gm, bm) = bitfield_masks?;
                for (s, d) in src
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .zip(dst.as_chunks_mut::<4>().0.iter_mut())
                {
                    let px = u16::from_le_bytes([s[0], s[1]]) as u32;
                    *d = [bm.extract(px), gm.extract(px), rm.extract(px), 255];
                }
            }
            _ => return None,
        }
    }

    CapturedFrame::new(PhysicalRect::new(0, 0, width as u32, height as u32), bgra).ok()
}

fn set_clipboard_bytes(format: u32, data: &[u8]) -> Result<(), PlatformError> {
    unsafe {
        let hmem: HGLOBAL = GlobalAlloc(GMEM_MOVEABLE, data.len())
            .map_err(|e| PlatformError::Clipboard(format!("GlobalAlloc: {e}")))?;
        let ptr = GlobalLock(hmem);
        if ptr.is_null() {
            let _ = GlobalFree(hmem);
            return Err(PlatformError::Clipboard("GlobalLock returned null".into()));
        }
        copy_nonoverlapping(data.as_ptr(), ptr as *mut u8, data.len());
        let _ = GlobalUnlock(hmem);

        // SetClipboardData 成功后内存所有权移交系统，仅失败时手动释放。
        if SetClipboardData(format, HANDLE(hmem.0)).is_err() {
            let _ = GlobalFree(hmem);
            return Err(PlatformError::Clipboard(format!(
                "SetClipboardData failed for format {format}"
            )));
        }
    }
    Ok(())
}

fn build_dibv5_bytes(frame: &CapturedFrame) -> Vec<u8> {
    let width = frame.width() as usize;
    let height = frame.height() as usize;
    let stride = width * 4;
    let pixel_bytes = stride * height;

    let header = BITMAPV5HEADER {
        bV5Size: size_of::<BITMAPV5HEADER>() as u32,
        bV5Width: frame.width() as i32,
        bV5Height: frame.height() as i32,
        bV5Planes: 1,
        bV5BitCount: 32,
        bV5Compression: BI_BITFIELDS,
        bV5SizeImage: pixel_bytes as u32,
        bV5RedMask: 0x00FF_0000,
        bV5GreenMask: 0x0000_FF00,
        bV5BlueMask: 0x0000_00FF,
        bV5AlphaMask: 0xFF00_0000,
        bV5CSType: LCS_SRGB,
        bV5Intent: LCS_GM_IMAGES as u32,
        ..Default::default()
    };

    let header_bytes = unsafe {
        std::slice::from_raw_parts(
            &header as *const BITMAPV5HEADER as *const u8,
            size_of::<BITMAPV5HEADER>(),
        )
    };

    let mut out = Vec::with_capacity(header_bytes.len() + pixel_bytes);
    out.extend_from_slice(header_bytes);

    // 采用自底向上行序，确保老版本 Win32 程序正确解析 DIBV5 位图。
    for row in (0..height).rev() {
        let start = row * stride;
        for &[b, g, r, _] in frame.bgra[start..start + stride].as_chunks::<4>().0 {
            out.extend_from_slice(&[b, g, r, 255]);
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_dib_decodes_32bpp_bitfields_with_custom_rgba_masks() {
        let mut bytes = Vec::new();
        let hdr = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 2,
            biHeight: -1,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_BITFIELDS.0,
            ..Default::default()
        };
        let hdr_bytes = unsafe {
            std::slice::from_raw_parts(
                &hdr as *const BITMAPINFOHEADER as *const u8,
                size_of::<BITMAPINFOHEADER>(),
            )
        };
        bytes.extend_from_slice(hdr_bytes);
        // RGBA 掩码（R 在低字节，B 在第 3 字节）
        bytes.extend_from_slice(&0x0000_00FFu32.to_le_bytes());
        bytes.extend_from_slice(&0x0000_FF00u32.to_le_bytes());
        bytes.extend_from_slice(&0x00FF_0000u32.to_le_bytes());
        // 像素 0: R=10, G=20, B=30 -> 预期 BGRA = [30, 20, 10, 255]
        bytes.extend_from_slice(&[10, 20, 30, 0]);
        // 像素 1: R=200, G=100, B=50 -> 预期 BGRA = [50, 100, 200, 255]
        bytes.extend_from_slice(&[200, 100, 50, 0]);

        let frame = parse_dib_bytes(&bytes).expect("valid 32bpp bitfields DIB");
        assert_eq!((frame.width(), frame.height()), (2, 1));
        assert_eq!(&frame.bgra[0..4], &[30, 20, 10, 255]);
        assert_eq!(&frame.bgra[4..8], &[50, 100, 200, 255]);
    }

    #[test]
    fn parse_dib_decodes_dibv5_and_16bpp_rgb565_bitfields() {
        // 1. BITMAPV5HEADER 测试（内部偏移 40..52 包含自定义掩码）
        let v5 = BITMAPV5HEADER {
            bV5Size: size_of::<BITMAPV5HEADER>() as u32,
            bV5Width: 1,
            bV5Height: -1,
            bV5Planes: 1,
            bV5BitCount: 32,
            bV5Compression: BI_BITFIELDS,
            bV5RedMask: 0xFF00_0000,
            bV5GreenMask: 0x00FF_0000,
            bV5BlueMask: 0x0000_FF00,
            ..Default::default()
        };
        let mut v5_bytes = unsafe {
            std::slice::from_raw_parts(
                &v5 as *const BITMAPV5HEADER as *const u8,
                size_of::<BITMAPV5HEADER>(),
            )
        }
        .to_vec();
        let px_be = 0xAA_BB_CC_00u32;
        v5_bytes.extend_from_slice(&px_be.to_le_bytes());
        let f5 = parse_dib_bytes(&v5_bytes).expect("valid BITMAPV5 bitfields");
        assert_eq!(&f5.bgra[0..4], &[0xCC, 0xBB, 0xAA, 255]);

        // 2. 16bpp RGB565 测试
        let mut rgb565 = Vec::new();
        let hdr16 = BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: 1,
            biHeight: -1,
            biPlanes: 1,
            biBitCount: 16,
            biCompression: BI_BITFIELDS.0,
            ..Default::default()
        };
        rgb565.extend_from_slice(unsafe {
            std::slice::from_raw_parts(
                &hdr16 as *const BITMAPINFOHEADER as *const u8,
                size_of::<BITMAPINFOHEADER>(),
            )
        });
        rgb565.extend_from_slice(&0xF800u32.to_le_bytes());
        rgb565.extend_from_slice(&0x07E0u32.to_le_bytes());
        rgb565.extend_from_slice(&0x001Fu32.to_le_bytes());
        // 纯红 (R=31, G=0, B=0) + 2 字节行对齐填充
        rgb565.extend_from_slice(&0xF800u16.to_le_bytes());
        rgb565.extend_from_slice(&[0, 0]);
        let f16 = parse_dib_bytes(&rgb565).expect("valid 16bpp RGB565 DIB");
        assert_eq!(&f16.bgra[0..4], &[0, 0, 255, 255]);
    }
}
