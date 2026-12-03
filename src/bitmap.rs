/* FL 12.5.0.59 to 26.1.7.5654 cap a DIB palette at 256 entries with a signed compare.
A biClrUsed with bit 31 set skips the cap and overflows a 1 KiB stack buffer. BeepMap and
Harmor reach this reader through a BMP in their plugin state. FL 26.2 fixed it.
Every output version is affected, so this rewrite is the one exception to byte-exact plugin state.
Write-up: https://zll.la/posts/fl-rce/ */

use crate::flp::{Flp, Payload};

const FILE_HEADER_LEN: usize = 14;
const CLR_USED_OFFSET: usize = 32;
const INFO_HEADER_SIZES: [u32; 5] = [40, 52, 56, 108, 124];

fn read_u32(b: &[u8], at: usize) -> Option<u32> {
    b.get(at..at + 4).map(|s| u32::from_le_bytes(s.try_into().unwrap()))
}

fn hostile_clr_used_at(b: &[u8], dib: usize) -> Option<usize> {
    let size = read_u32(b, dib)?;
    if !INFO_HEADER_SIZES.contains(&size) {
        return None;
    }
    let at = dib + CLR_USED_OFFSET;
    (read_u32(b, at)? >= 0x8000_0000).then_some(at)
}

pub fn hostile_offsets(b: &[u8], headerless_dib: bool) -> Vec<usize> {
    let mut out = Vec::new();
    if headerless_dib {
        out.extend(hostile_clr_used_at(b, 0));
    }
    for at in 0..b.len().saturating_sub(1) {
        if b[at] == b'B' && b[at + 1] == b'M' {
            out.extend(hostile_clr_used_at(b, at + FILE_HEADER_LEN));
        }
    }
    out
}

pub fn neutralize_bytes(b: &mut [u8], headerless_dib: bool) -> usize {
    let offsets = hostile_offsets(b, headerless_dib);
    for &at in &offsets {
        b[at..at + 4].copy_from_slice(&0u32.to_le_bytes());
    }
    offsets.len()
}

pub fn count(flp: &Flp) -> usize {
    flp.events
        .iter()
        .filter_map(|e| e.blob())
        .map(|b| hostile_offsets(b, false).len())
        .sum()
}

pub fn neutralize(flp: &mut Flp) -> usize {
    flp.events
        .iter_mut()
        .map(|e| match &mut e.payload {
            Payload::Blob(b) => neutralize_bytes(b, false),
            _ => 0,
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flp::Event;

    fn bmp(clr_used: u32) -> Vec<u8> {
        let mut b = vec![0u8; FILE_HEADER_LEN + 40 + 16];
        b[0..2].copy_from_slice(b"BM");
        b[14..18].copy_from_slice(&40u32.to_le_bytes());
        b[26..28].copy_from_slice(&1u16.to_le_bytes());
        b[28..30].copy_from_slice(&8u16.to_le_bytes());
        b[46..50].copy_from_slice(&clr_used.to_le_bytes());
        b
    }

    fn state_with(image: &[u8]) -> Vec<u8> {
        let mut s = vec![0xAAu8; 0x40];
        s.extend_from_slice(&(image.len() as u32).to_le_bytes());
        s.extend_from_slice(image);
        s
    }

    fn flp_with(blob: Vec<u8>) -> Flp {
        Flp {
            format: 0,
            n_channels: 1,
            ppq: 96,
            header_raw: vec![0, 0, 1, 0, 96, 0],
            events: vec![
                Event { op: 0x40, payload: Payload::U16(0) },
                Event { op: 0xD5, payload: Payload::Blob(blob) },
            ],
            trailing: Vec::new(),
        }
    }

    #[test]
    fn neutralizes_signed_palette_count() {
        let mut flp = flp_with(state_with(&bmp(0x8000_01DE)));
        assert_eq!(count(&flp), 1);
        assert_eq!(neutralize(&mut flp), 1);
        assert_eq!(count(&flp), 0);
        let b = flp.events[1].blob().unwrap();
        assert_eq!(read_u32(b, 0x44 + 46), Some(0));
        assert_eq!(read_u32(b, 0x44 + 14), Some(40));
    }

    #[test]
    fn keeps_valid_palette_counts() {
        for clr_used in [0u32, 16, 256, 300, 0x7FFF_FFFF] {
            let mut flp = flp_with(state_with(&bmp(clr_used)));
            assert_eq!(neutralize(&mut flp), 0);
            assert_eq!(flp.events[1].blob().unwrap(), &state_with(&bmp(clr_used))[..]);
        }
    }

    #[test]
    fn ignores_core_header_and_truncated_header() {
        let mut core = bmp(0x8000_0000);
        core[14..18].copy_from_slice(&12u32.to_le_bytes());
        assert!(hostile_offsets(&core, false).is_empty());
        let truncated = &bmp(0x8000_0000)[..40];
        assert!(hostile_offsets(truncated, false).is_empty());
    }

    #[test]
    fn neutralizes_headerless_dib() {
        let mut dib = bmp(0xFFFF_FFFF)[FILE_HEADER_LEN..].to_vec();
        assert_eq!(neutralize_bytes(&mut dib, false), 0);
        assert_eq!(neutralize_bytes(&mut dib, true), 1);
        assert_eq!(read_u32(&dib, CLR_USED_OFFSET), Some(0));
    }
}
