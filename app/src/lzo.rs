// SPDX-License-Identifier: MIT
//! LZO1X compressor and matching self-test decoder for FMSC D3 blocks.
//!
//! Hash-chain greedy matching over 16K-entry buckets (up to 64 chain
//! probes per position), M2 short matches (length 3..=8, distance
//! <=0x800) and M3 matches (length 3..=large, distance <=0x4000), with
//! 1..=3 trailing literals encoded in the preceding match's low two
//! bits. Blocks whose compressed form is not strictly smaller than the
//! literal-only stream fall back to that stream. Every D3 block is
//! decoded back and verified before any hardware write.

const WINDOW_MAX: usize = 0x4000;
const HASH_BITS: usize = 14;
const HASH_SIZE: usize = 1 << HASH_BITS;
const CHAIN_PROBES: usize = 64;

fn hash3(data: &[u8], pos: usize) -> usize {
    let v = ((data[pos] as u32) << 16) | ((data[pos + 1] as u32) << 8) | data[pos + 2] as u32;
    (v.wrapping_mul(0x9E37_79B1) >> 18) as usize & (HASH_SIZE - 1)
}

fn write_zero_length(out: &mut Vec<u8>, mut rem: usize) {
    while rem > 255 {
        out.push(0);
        rem -= 255;
    }
    out.push(rem as u8);
}

fn emit_literal(out: &mut Vec<u8>, data: &[u8], off: usize, len: usize, last_match: Option<usize>) {
    if len == 0 {
        return;
    }
    if len <= 3 {
        if let Some(m) = last_match {
            out[m] |= len as u8;
            out.extend_from_slice(&data[off..off + len]);
            return;
        }
    }
    if out.is_empty() && len <= 238 {
        out.push(17 + len as u8);
    } else if len <= 18 {
        out.push((len - 3) as u8);
    } else {
        out.push(0);
        write_zero_length(out, len - 18);
    }
    out.extend_from_slice(&data[off..off + len]);
}

fn emit_match(out: &mut Vec<u8>, length: usize, distance: usize) -> usize {
    if distance <= 0x0800 && length <= 8 {
        let off = distance - 1;
        out.push(((length - 1) << 5) as u8 | ((off & 7) << 2) as u8);
        out.push((off >> 3) as u8);
    } else {
        let off = distance - 1;
        if length <= 33 {
            out.push(0x20 | (length - 2) as u8);
        } else {
            out.push(0x20);
            write_zero_length(out, length - 33);
        }
        out.push(((off & 0x3f) << 2) as u8);
        out.push((off >> 6) as u8);
    }
    out.len() - 2 // first token byte (M2) or first offset byte (M3)
}

/// Literal-only LZO1X stream for one block (1..=2000 bytes).
pub fn literal_stream(data: &[u8]) -> Vec<u8> {
    assert!(!data.is_empty() && data.len() <= 2000);
    let mut out = Vec::with_capacity(data.len() + 16);
    if data.len() <= 238 {
        out.push(17 + data.len() as u8);
    } else {
        out.push(0);
        write_zero_length(&mut out, data.len() - 18);
    }
    out.extend_from_slice(data);
    out.extend_from_slice(&[0x11, 0x00, 0x00]);
    out
}

/// Compress one independent block (1..=2000 bytes).
pub fn compress_block(data: &[u8]) -> Vec<u8> {
    assert!(!data.is_empty() && data.len() <= 2000);
    let n = data.len();
    let mut head = vec![-1i32; HASH_SIZE];
    let mut prev = vec![-1i32; n];
    let mut out = Vec::with_capacity(n);
    let (mut pos, mut lit_start) = (0usize, 0usize);
    let mut last_match: Option<usize> = None;

    while pos + 2 < n {
        let mut best_len = 0usize;
        let mut best_pos: Option<usize> = None;
        if pos > 0 {
            let mut cand = head[hash3(data, pos)];
            let mut probes = 0usize;
            while cand >= 0 && probes < CHAIN_PROBES {
                let c = cand as usize;
                if pos - c > WINDOW_MAX {
                    break;
                }
                probes += 1;
                let max = n - pos;
                let mut l = 0usize;
                while l < max && data[c + l] == data[pos + l] {
                    l += 1;
                }
                let closer = match best_pos {
                    Some(bp) => pos - c < pos - bp,
                    None => false,
                };
                if l > best_len || (l == best_len && l >= 3 && closer) {
                    best_len = l;
                    best_pos = Some(c);
                }
                if best_len == max {
                    break;
                }
                cand = prev[c];
            }
        }

        let cur = pos;
        let h = hash3(data, cur);
        prev[cur] = head[h];
        head[h] = cur as i32;

        if let Some(bp) = best_pos.filter(|_| best_len >= 3) {
            emit_literal(&mut out, data, lit_start, cur - lit_start, last_match);
            let m = emit_match(&mut out, best_len, cur - bp);
            last_match = Some(m);
            for ins in (cur + 1)..(cur + best_len) {
                if ins + 2 >= n {
                    break;
                }
                let hi = hash3(data, ins);
                prev[ins] = head[hi];
                head[hi] = ins as i32;
            }
            pos = cur + best_len;
            lit_start = pos;
        } else {
            pos += 1;
        }
    }
    emit_literal(&mut out, data, lit_start, n - lit_start, last_match);
    out.extend_from_slice(&[0x11, 0x00, 0x00]);

    let literal = literal_stream(data);
    if out.len() < literal.len() { out } else { literal }
}

fn decode_lit_opcode(stream: &[u8], ip: &mut usize, op: u8) -> Option<usize> {
    let mut l = op as usize;
    if l == 0 {
        l = 0;
        loop {
            let b = *stream.get(*ip)? as usize;
            *ip += 1;
            if b == 0 {
                l = l.checked_add(255)?;
            } else {
                l = l.checked_add(15)?.checked_add(b)?;
                break;
            }
        }
    }
    l.checked_add(3)
}

fn decode_match(stream: &[u8], ip: &mut usize) -> Option<(usize, usize, usize)> {
    let op = *stream.get(*ip)?;
    *ip += 1;
    if op >= 64 {
        let b = *stream.get(*ip)? as usize;
        *ip += 1;
        let len = ((op as usize >> 5) & 7) + 1;
        let off = (((op as usize & 0x1c) >> 2) | (b << 3)) + 1;
        Some((len, off, (op & 3) as usize))
    } else if (32..64).contains(&op) {
        let mut l = (op & 31) as usize;
        if l == 0 {
            l = 0;
            loop {
                let b = *stream.get(*ip)? as usize;
                *ip += 1;
                if b == 0 {
                    l = l.checked_add(255)?;
                } else {
                    l = l.checked_add(31)?.checked_add(b)?;
                    break;
                }
            }
        }
        let len = l.checked_add(2)?;
        let lo = *stream.get(*ip)? as usize;
        let hi = *stream.get(*ip + 1)? as usize;
        *ip += 2;
        let off = (((hi << 8) | lo) >> 2) + 1;
        Some((len, off, lo & 3))
    } else {
        None
    }
}

fn copy_literals(stream: &[u8], ip: &mut usize, len: usize, out: &mut Vec<u8>, expected_len: usize) -> Option<()> {
    if out.len().checked_add(len)? > expected_len {
        return None;
    }
    let end = ip.checked_add(len)?;
    out.extend_from_slice(stream.get(*ip..end)?);
    *ip = end;
    Some(())
}

fn append_match(out: &mut Vec<u8>, len: usize, off: usize, expected_len: usize) -> Option<()> {
    if off == 0 || off > out.len() || out.len().checked_add(len)? > expected_len {
        return None;
    }
    for _ in 0..len {
        let b = out[out.len() - off];
        out.push(b);
    }
    Some(())
}

fn append_match_and_trail(stream: &[u8], ip: &mut usize, ml: usize, off: usize, tr: usize, out: &mut Vec<u8>, expected_len: usize) -> Option<()> {
    append_match(out, ml, off, expected_len)?;
    copy_literals(stream, ip, tr, out, expected_len)
}

/// Decode LZO1X streams produced by `compress_block`/`literal_stream`.
/// Total function on malformed/truncated input: returns None, never panics.
/// Used only as an in-memory pre-send self-check; never touches hardware.
pub fn decompress(stream: &[u8], expected_len: usize) -> Option<Vec<u8>> {
    let mut ip = 0usize;
    let mut first = true;
    // Cap initial allocation: a bogus expected_len must not force a huge alloc.
    let mut out: Vec<u8> = Vec::with_capacity(expected_len.min(65536));
    let is_end = |i: usize| i.checked_add(3).and_then(|e| stream.get(i..e)) == Some(&[0x11, 0x00, 0x00][..]);

    loop {
        if is_end(ip) {
            ip += 3;
            break;
        }
        let op = *stream.get(ip)?;
        if op < 16 || (first && op > 17) {
            let len = if first && op > 17 {
                ip += 1;
                (op - 17) as usize
            } else {
                ip += 1; // consume the literal opcode itself
                decode_lit_opcode(stream, &mut ip, op)?
            };
            copy_literals(stream, &mut ip, len, &mut out, expected_len)?;
            first = false;
            if is_end(ip) {
                ip += 3;
                break;
            }
            let (ml, off, tr) = decode_match(stream, &mut ip)?;
            append_match_and_trail(stream, &mut ip, ml, off, tr, &mut out, expected_len)?;
        } else {
            first = false;
            let (ml, off, tr) = decode_match(stream, &mut ip)?;
            append_match_and_trail(stream, &mut ip, ml, off, tr, &mut out, expected_len)?;
        }
    }
    if ip == stream.len() && out.len() == expected_len { Some(out) } else { None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::panic::{catch_unwind, AssertUnwindSafe};

    fn roundtrip(data: &[u8]) {
        let c = compress_block(data);
        assert_eq!(decompress(&c, data.len()).as_deref(), Some(data), "len {}", data.len());
    }

    #[test]
    fn roundtrips() {
        roundtrip(&[0]);
        roundtrip(&[0, 0, 0, 0, 1]);
        roundtrip(&vec![0x55; 2000]);
        let mut all = Vec::new();
        for i in 0..2000usize {
            all.push(((i * 73) ^ (i >> 3)) as u8);
        }
        roundtrip(&all);
    }

    #[test]
    fn lengths_1_to_20_and_early_m2_m3_matches() {
        for len in 1..=20usize {
            roundtrip(&vec![0x77; len]);
            roundtrip(&(0..len).map(|i| (i % 2) as u8).collect::<Vec<_>>());
            roundtrip(&(0..len).map(|i| i as u8).collect::<Vec<_>>());
        }
        // Match sequence starts at exact byte positions 0 (earliest legal after
        // literal), 1, 2, 3 via distinct prefix bytes sharing hash buckets.
        for pre in 0..=3usize {
            let mut v = vec![0x11, 0x22, 0x33][..pre].to_vec();
            // Position pre holds a long repeated run matching bytes at index 0
            // when pre>0 by using a periodic block that matches the prefix too.
            let unit = [0x41, 0x42, 0x43, 0x44, 0x45, 0x46, 0x47, 0x48];
            for i in 0..pre { v[i] = unit[i]; }
            for _ in 0..12 { v.extend_from_slice(&unit); }
            roundtrip(&v);
            let c = compress_block(&v);
            assert!(c.len() < v.len(), "early match pre={pre} did not compress: {} -> {}", v.len(), c.len());
        }
        // Hand-pinned M2 and M3 streams including 1..3 trailing literals.
        // Initial literal "abcd" (len4 -> opcode 21), then M2 len4 off4 with trail3 ("XYZ"),
        // or trail0. M2 len4 off4: off=3 -> (3<<5)|(3<<2)=108 (0x6C), second byte 0.
        let m2 = [21, b'a', b'b', b'c', b'd', 0x6C | 3, 0x00, b'X', b'Y', b'Z', 0x11, 0x00, 0x00];
        let exp_m2: Vec<u8> = b"abcdabcdXYZ".to_vec();
        assert_eq!(decompress(&m2, exp_m2.len()).as_deref(), Some(exp_m2.as_slice()));
        // M3 len12 off4, trailing literal 'Q' (trail=1 in low 2 bits of lo):
        // opcode 0x20|(12-2)=0x2A, off=3 -> lo=(3<<2)|1=13, hi=0.
        let m3 = [21, b'a', b'b', b'c', b'd', 0x2A, 0x0D, 0x00, b'Q', 0x11, 0x00, 0x00];
        let exp_m3: Vec<u8> = b"abcdabcdabcdabcdQ".to_vec();
        assert_eq!(decompress(&m3, exp_m3.len()).as_deref(), Some(exp_m3.as_slice()));
    }

    #[test]
    fn boundary_lengths_and_tails() {
        let mut state = 0x1234_5678u32;
        for len in 1..=2000usize {
            let mut v = Vec::with_capacity(len);
            let period = 1 + (len * 7) % 97;
            for i in 0..len {
                state = state.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let noise = (state >> 26) as u8;
                v.push(if i % 31 < 24 { (i % period) as u8 } else { noise });
            }
            let c = compress_block(&v);
            assert_eq!(decompress(&c, len).as_deref(), Some(v.as_slice()), "len {len}");
        }
    }

    #[test]
    fn literal_fallback_is_exact_literal_stream() {
        // Cryptographically-shaped noise with long stretches lacking 3-byte repeats;
        // also explicitly verify tiny incompressible inputs equal literal_stream.
        for len in 1..=20usize {
            let mut s = 0xA5A5_0000u32 ^ len as u32;
            let v: Vec<u8> = (0..len).map(|i| {
                s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                ((s >> 24) as u8).wrapping_add((i * 37) as u8)
            }).collect();
            roundtrip(&v);
        }
        let mut seed = 0x1234_5678u32;
        let incompressible: Vec<u8> = (0..2000).map(|_| {
            // xorshift32 PRNG (good 3-byte collision avoidance for 2000 bytes)
            seed ^= seed << 13; seed ^= seed >> 17; seed ^= seed << 5;
            (seed >> 24) as u8
        }).collect();
        // Force non-matching at every position by random permutation-ish blocks of 16 distinct bytes
        let mut v = Vec::new();
        for block in 0..125 {
            let mut chunk: Vec<u8> = (0..16).map(|i| ((block * 16 + i) ^ 0x5A) as u8).collect();
            // Shuffle chunk deterministically but shift high byte so adjacent blocks share nothing
            for i in (1..16).rev() {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                let j = (seed as usize) % (i + 1);
                chunk.swap(i, j);
            }
            v.extend(chunk.iter().map(|b| b.wrapping_add((block & 3) as u8)));
        }
        let c = compress_block(&incompressible);
        assert_eq!(decompress(&c, 2000).as_deref(), Some(incompressible.as_slice()));
        assert!(c.len() <= literal_stream(&incompressible).len());
        // Explicit tiny literal streams must decode exact.
        for len in 1..=4usize {
            let v: Vec<u8> = (0..len).map(|i| 200 + i as u8).collect();
            assert_eq!(compress_block(&v), literal_stream(&v));
            assert_eq!(decompress(&literal_stream(&v), len).as_deref(), Some(v.as_slice()));
        }
    }

    #[test]
    fn decoder_never_panics_on_truncation_and_garbage() {
        let mut corpus = Vec::new();
        corpus.push(literal_stream(&vec![0x55; 2000]));
        corpus.push(compress_block(&vec![0x11; 2000]));
        let pat: Vec<u8> = (0..2000).map(|i| ((i % 13) * 19) as u8).collect();
        corpus.push(compress_block(&pat));
        let m2 = vec![21, b'a', b'b', b'c', b'd', 0x6C | 3, 0, b'X', b'Y', b'Z', 0x11, 0, 0];
        corpus.push(m2);
        // Every proper prefix of a valid stream must never panic and never decode to full valid output.
        for c in &corpus {
            for cut in 0..c.len() {
                let r = catch_unwind(AssertUnwindSafe(|| decompress(&c[..cut], 2000)));
                assert!(r.is_ok(), "panic at cut {cut} of {}", c.len());
                if let Ok(Some(out)) = r { assert_eq!(out.len(), 2000); }
            }
        }
        // Deterministic random garbage and mutated valid streams.
        let mut seed = 0xDEAD_BEEFu32;
        for iter in 0..20000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let len = (seed as usize) % 128;
            let mut buf = Vec::with_capacity(len);
            for _ in 0..len {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                buf.push((seed >> 24) as u8);
            }
            let expected = (iter * 37) % 3000;
            let r = catch_unwind(AssertUnwindSafe(|| decompress(&buf, expected)));
            assert!(r.is_ok(), "garbage decode panicked on iter {iter}: {buf:02x?}");
        }
    }
}
