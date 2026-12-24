// SPDX-License-Identifier: MIT
//! Minimal LZO1X compressor (original implementation) for FMSC D3 blocks.
//!
//! Emits a conservative subset of LZO1X: literal runs plus M3 matches
//! (opcode 001xxxxx) with zero trailing literals, terminated by the
//! standard end marker 11 00 00. The encoding was verified byte-for-byte
//! against the system liblzo2 decompressor during development
//! (2026-12-22); `decompress` below is a matching decoder used only for
//! round-trip self-tests, including a startup check before any D3 send.
//!
//! Literal-only fallback: a block whose compressed form is not smaller
//! than the literal-only stream uses the literal stream instead (the
//! FMSC tool's `--compression literal` mode is still D3, per its
//! docs/advanced-use.md).

use std::collections::HashMap;

fn emit_literal_run(out: &mut Vec<u8>, lits: &[u8], initial: bool) {
    let n = lits.len();
    debug_assert!(n >= 4 || (initial && n >= 1));
    if initial && (4..=238).contains(&n) {
        out.push(17 + n as u8);
    } else if n - 3 < 16 {
        // Literal-run opcode 1..=15 encodes length 4..=18.
        // (Opcode 0 is the extended-length marker, so length 3 is not
        // encodable this way; the compressor never emits it.)
        out.push((n - 3) as u8);
    } else {
        out.push(0);
        let mut rem = n - 3 - 15;
        while rem > 255 {
            out.push(0);
            rem -= 255;
        }
        out.push(rem as u8);
    }
    out.extend_from_slice(lits);
}

fn emit_match(out: &mut Vec<u8>, length: usize, offset: usize) {
    // M3: opcode 32 + (length - 2) for length 3..=33, else opcode 32
    // followed by an extended length (31 + 255*k + last, last 1..=255).
    debug_assert!(length >= 3 && (1..=16384).contains(&offset));
    if length <= 33 {
        out.push(32 + (length - 2) as u8);
    } else {
        out.push(32);
        let mut rem = length - 33;
        while rem > 255 {
            out.push(0);
            rem -= 255;
        }
        out.push(rem as u8);
    }
    let v = ((offset - 1) << 2) as u16; // trailing literals = 0
    out.push((v & 0xFF) as u8);
    out.push((v >> 8) as u8);
}

/// Literal-only LZO1X stream for one block (1..=2000 bytes).
pub fn literal_stream(data: &[u8]) -> Vec<u8> {
    assert!(!data.is_empty() && data.len() <= 2000);
    let mut out = Vec::with_capacity(data.len() + 16);
    if data.len() <= 238 {
        out.push(17 + data.len() as u8);
    } else {
        out.push(0);
        let mut rem = data.len() - 18;
        while rem > 255 {
            out.push(0);
            rem -= 255;
        }
        out.push(rem as u8);
    }
    out.extend_from_slice(data);
    out.extend_from_slice(&[0x11, 0x00, 0x00]);
    out
}

/// Compress one block (<= 2000 bytes). Falls back to the literal stream
/// when that is not larger.
pub fn compress_block(data: &[u8]) -> Vec<u8> {
    assert!(!data.is_empty() && data.len() <= 2000);
    let n = data.len();
    let mut out: Vec<u8> = Vec::new();
    let mut table: HashMap<[u8; 3], usize> = HashMap::new();
    let mut i = 0usize;
    let mut lit_start = 0usize;
    let mut first = true;
    while i + 3 <= n {
        let key = [data[i], data[i + 1], data[i + 2]];
        let cand = table.insert(key, i);
        let mut matched = false;
        if let Some(c) = cand {
            if c < i && i - c <= 16384 {
                let mut l = 3;
                while i + l < n && data[c + l] == data[i + l] {
                    l += 1;
                }
                // Never leave 1..=3 trailing literals: they cannot be
                // encoded as a literal run after a match.
                while (1..=3).contains(&(n - (i + l))) && l > 3 {
                    l -= 1;
                }
                let litlen = i - lit_start;
                if !(1..=3).contains(&(n - (i + l)))
                    && !(first && litlen < 4)
                    && (first || litlen == 0 || litlen >= 4)
                {
                    if litlen > 0 {
                        emit_literal_run(&mut out, &data[lit_start..i], first);
                        first = false;
                    }
                    emit_match(&mut out, l, i - c);
                    for p in i + 1..(i + l).min(n.saturating_sub(2)) {
                        table.insert([data[p], data[p + 1], data[p + 2]], p);
                    }
                    i += l;
                    lit_start = i;
                    matched = true;
                }
            }
        }
        if !matched {
            i += 1;
        }
    }
    if lit_start < n {
        emit_literal_run(&mut out, &data[lit_start..], first);
    }
    out.extend_from_slice(&[0x11, 0x00, 0x00]);
    let literal = literal_stream(data);
    if literal.len() <= out.len() {
        literal
    } else {
        out
    }
}

/// Decoder for the subset emitted above (plus literal streams), for
/// round-trip verification. Returns None on any inconsistency.
pub fn decompress(stream: &[u8], expected_len: usize) -> Option<Vec<u8>> {
    let mut out: Vec<u8> = Vec::with_capacity(expected_len);
    let mut ip = 0usize;
    let mut first = true;
    loop {
        if stream[ip..].starts_with(&[0x11, 0x00, 0x00]) {
            break;
        }
        let op = *stream.get(ip)?;
        ip += 1;
        if first && op > 17 {
            let len = (op - 17) as usize;
            out.extend_from_slice(stream.get(ip..ip + len)?);
            ip += len;
            first = false;
            continue;
        }
        first = false;
        if op < 16 {
            // Literal run.
            let mut len = op as usize;
            if len == 0 {
                loop {
                    let b = *stream.get(ip)?;
                    ip += 1;
                    if b == 0 {
                        len += 255;
                    } else {
                        len += 15 + b as usize;
                        break;
                    }
                }
            }
            len += 3;
            out.extend_from_slice(stream.get(ip..ip + len)?);
            ip += len;
            continue;
        }
        if !(32..64).contains(&op) {
            // Only M3 matches and the end marker are emitted.
            if op == 0x11 {
                // End marker is 11 00 00; 0x11 is < 16 so this is
                // unreachable, kept for clarity.
                break;
            }
            return None;
        }
        let mut len = (op & 31) as usize;
        if len == 0 {
            loop {
                let b = *stream.get(ip)?;
                ip += 1;
                if b == 0 {
                    len += 255;
                } else {
                    len += 31 + b as usize;
                    break;
                }
            }
        }
        len += 2;
        let lo = *stream.get(ip)? as usize;
        let hi = *stream.get(ip + 1)? as usize;
        ip += 2;
        if lo & 3 != 0 {
            return None; // trailing literals are never emitted
        }
        let offset = ((hi << 8 | lo) >> 2) + 1;
        if offset > out.len() {
            return None;
        }
        for _ in 0..len {
            let b = out[out.len() - offset];
            out.push(b);
        }
        // End marker check: after a match, 11 00 00 terminates. It is
        // also handled by the literal-run branch guard below.
        if stream[ip..].starts_with(&[0x11, 0x00, 0x00]) {
            break;
        }
    }
    if out.len() == expected_len {
        Some(out)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn roundtrip(data: &[u8]) {
        let c = compress_block(data);
        assert_eq!(decompress(&c, data.len()).as_deref(), Some(data), "len {}", data.len());
    }

    #[test]
    fn roundtrips() {
        roundtrip(&vec![0x55; 2000]);
        roundtrip(&vec![0x55; 100]);
        roundtrip(&vec![0x55; 4]);
        let seq: Vec<u8> = (0..1024).map(|i| (i % 256) as u8).collect();
        roundtrip(&seq);
        let mut mixed = vec![0x55; 500];
        mixed.extend(vec![0x00; 100]);
        mixed.extend(vec![0x55; 500]);
        roundtrip(&mixed);
        let mut x: u32 = 1;
        let rand: Vec<u8> = (0..2000)
            .map(|_| {
                x = x.wrapping_mul(1103515245).wrapping_add(12345);
                (x >> 16) as u8
            })
            .collect();
        roundtrip(&rand);
        let sparse: Vec<u8> = (0..2000).map(|i| [0x55, 0x55, 0x55, 0x00, 0xFF][i % 5]).collect();
        roundtrip(&sparse);
    }

    #[test]
    fn white_block_compresses_hard() {
        assert!(compress_block(&vec![0x55; 2000]).len() < 32);
    }
}
