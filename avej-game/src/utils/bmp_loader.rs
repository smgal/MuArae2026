//! 원본 게임 BMP 읽기 로직 포팅 (USmD3D9Ex.pas LoadD3DBitmapSub / LoadBitmapFromFile)
//! BMP 파일 헤더 파싱 후 1비트/24비트 픽셀을 RGBA 버퍼로 디코딩

use std::io::{Cursor, Read, Seek, SeekFrom};

/// Windows BITMAPFILEHEADER (14 bytes)
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct BmpFileHeader {
    bf_type: u16, // 'BM' = 0x4D42
    bf_size: u32,
    bf_reserved1: u16,
    bf_reserved2: u16,
    bf_off_bits: u32,
}

/// Windows BITMAPINFOHEADER (40 bytes)
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct BmpInfoHeader {
    bi_size: u32,
    bi_width: i32,
    bi_height: i32,
    bi_planes: u16,
    bi_bit_count: u16,
    bi_compression: u32,
    bi_size_image: u32,
    bi_x_pels_per_meter: i32,
    bi_y_pels_per_meter: i32,
    bi_clr_used: u32,
    bi_clr_important: u32,
}

/// BMP 디코딩 결과: RGBA 픽셀 버퍼 (row-major, top row first)
#[derive(Debug)]
pub struct BmpDecoded {
    pub width: u32,
    pub height: u32,
    /// RGBA, 4 bytes per pixel, row-major, top row first
    pub rgba: Vec<u8>,
}

fn read_file_header(r: &mut impl Read) -> std::io::Result<BmpFileHeader> {
    let mut buf = [0u8; 14];
    r.read_exact(&mut buf)?;
    Ok(BmpFileHeader {
        bf_type: u16::from_le_bytes([buf[0], buf[1]]),
        bf_size: u32::from_le_bytes([buf[2], buf[3], buf[4], buf[5]]),
        bf_reserved1: u16::from_le_bytes([buf[6], buf[7]]),
        bf_reserved2: u16::from_le_bytes([buf[8], buf[9]]),
        bf_off_bits: u32::from_le_bytes([buf[10], buf[11], buf[12], buf[13]]),
    })
}

fn read_info_header(r: &mut impl Read) -> std::io::Result<BmpInfoHeader> {
    let mut buf = [0u8; 40];
    r.read_exact(&mut buf)?;
    Ok(BmpInfoHeader {
        bi_size: u32::from_le_bytes([buf[0], buf[1], buf[2], buf[3]]),
        bi_width: i32::from_le_bytes([buf[4], buf[5], buf[6], buf[7]]),
        bi_height: i32::from_le_bytes([buf[8], buf[9], buf[10], buf[11]]),
        bi_planes: u16::from_le_bytes([buf[12], buf[13]]),
        bi_bit_count: u16::from_le_bytes([buf[14], buf[15]]),
        bi_compression: u32::from_le_bytes([buf[16], buf[17], buf[18], buf[19]]),
        bi_size_image: u32::from_le_bytes([buf[20], buf[21], buf[22], buf[23]]),
        bi_x_pels_per_meter: i32::from_le_bytes([buf[24], buf[25], buf[26], buf[27]]),
        bi_y_pels_per_meter: i32::from_le_bytes([buf[28], buf[29], buf[30], buf[31]]),
        bi_clr_used: u32::from_le_bytes([buf[32], buf[33], buf[34], buf[35]]),
        bi_clr_important: u32::from_le_bytes([buf[36], buf[37], buf[38], buf[39]]),
    })
}

/// 원본 로직: BMP 바이트 스트림을 RGBA 버퍼로 디코딩
/// - 1비트: 비트 1 = 흰색(0xFF,0xFF,0xFF,0xFF), 0 = 검정(0,0,0,0xFF)
/// - 24비트: BGR → RGBA, color_key 일치 시 알파 0
pub fn decode_bmp_to_rgba(
    bytes: &[u8],
    color_key_24bit: Option<u32>,
) -> Result<BmpDecoded, String> {
    let mut cur = Cursor::new(bytes);

    let fh = read_file_header(&mut cur).map_err(|e| e.to_string())?;
    if fh.bf_type != 0x4D42 {
        return Err("not a BMP file (missing BM)".to_string());
    }

    let ih = read_info_header(&mut cur).map_err(|e| e.to_string())?;
    cur.seek(SeekFrom::Start(fh.bf_off_bits as u64))
        .map_err(|e| e.to_string())?;

    let width = ih.bi_width.unsigned_abs();
    let height = ih.bi_height.unsigned_abs();
    let depth = ih.bi_bit_count;

    // BMP 행 정렬: 4바이트(DWORD) 단위 (원본 Delphi는 (width*depth+7)/8 사용, 표준은 4바이트 정렬)
    let sour_bpl = match depth {
        1 => ((width as usize + 31) / 32) * 4,
        24 => ((width as usize * 3 + 3) / 4) * 4,
        _ => ((width as usize * depth as usize) + 7) / 8,
    };
    let dest_bpl = width as usize * 4; // RGBA

    let mut rgba = vec![0u8; dest_bpl * height as usize];

    match depth {
        1 => {
            // 원본: 1비트, 비트 1 = 흰색, 0 = 검정. BMP 행은 보통 하단부터
            let mut row_buf = vec![0u8; sour_bpl];
            for y in 0..height {
                cur.read_exact(&mut row_buf).map_err(|e| e.to_string())?;
                // 원본처럼 (height-1-y)에 쓰면 파일 첫 행이 화면 하단 → 우리는 top row first로 쓸 거라 y 그대로
                let dest_y = height as usize - 1 - y as usize;
                let base = dest_y * dest_bpl;
                for x in 0..width {
                    let bit = (row_buf[x as usize / 8] >> (7 - (x % 8))) & 1;
                    let v = if bit != 0 { 0xFF } else { 0x00 };
                    rgba[base + (x as usize) * 4 + 0] = v;
                    rgba[base + (x as usize) * 4 + 1] = v;
                    rgba[base + (x as usize) * 4 + 2] = v;
                    rgba[base + (x as usize) * 4 + 3] = 0xFF;
                }
            }
        }
        24 => {
            let color_key = color_key_24bit.unwrap_or(0) & 0x00_FF_FF_FF;
            let mut row_buf = vec![0u8; sour_bpl];
            for y in 0..height {
                cur.read_exact(&mut row_buf).map_err(|e| e.to_string())?;
                let dest_y = height as usize - 1 - y as usize;
                let base = dest_y * dest_bpl;
                for x in 0..width {
                    let i = (x as usize) * 3;
                    let b = row_buf[i] as u32;
                    let g = row_buf[i + 1] as u32;
                    let r = row_buf[i + 2] as u32;
                    let color = b | (g << 8) | (r << 16);
                    let (r8, g8, b8, a8) = if color == color_key {
                        (0u8, 0u8, 0u8, 0u8)
                    } else {
                        (r as u8, g as u8, b as u8, 0xFF)
                    };
                    rgba[base + (x as usize) * 4 + 0] = r8;
                    rgba[base + (x as usize) * 4 + 1] = g8;
                    rgba[base + (x as usize) * 4 + 2] = b8;
                    rgba[base + (x as usize) * 4 + 3] = a8;
                }
            }
        }
        _ => return Err(format!("unsupported BMP bit count: {}", depth)),
    }

    Ok(BmpDecoded {
        width,
        height,
        rgba,
    })
}
