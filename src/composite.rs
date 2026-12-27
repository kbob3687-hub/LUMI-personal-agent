//! Inverse affine sampling for LUMI's padded little joint textures.
//!
//! The source is premultiplied RGBA. During interpolation each channel gets
//! 16 bits of space, enough for a weighted sum of 255 * 256 and rounding.
//! This keeps the common path allocation-free without unsafe pixel access.
use tiny_skia::{Pixmap, Transform};

const MASK: u64 = 0x00ff_00ff_00ff_00ff;
const HALF: u64 = 0x0080_0080_0080_0080;
#[inline]
fn unpack(color: [u8; 4]) -> u64 {
    let v = u32::from_le_bytes(color) as u64;
    (v | (v << 24)) & MASK
}
#[inline]
fn pack(v: u64) -> [u8; 4] {
    ((v | (v >> 24)) as u32).to_le_bytes()
}
#[inline]
fn weighted(a: u64, b: u64, t: u64) -> u64 {
    ((a * (256 - t) + b * t + HALF) >> 8) & MASK
}
#[inline]
fn over(src: u64, back: &mut [u8; 4]) {
    let a = src >> 48;
    if a == 0 {
        return;
    }
    if a == 255 || back[3] == 0 {
        *back = pack(src);
        return;
    }
    let k = 256 - a - (a >> 7);
    *back = pack(src + (((unpack(*back) * k + HALF) >> 8) & MASK));
}
pub fn blit(dst: &mut Pixmap, tile: &Pixmap, tr: Transform, offset: impl Fn(f32) -> [f32; 2]) {
    let Some(inv) = tr.invert() else {
        return;
    };
    let (w, h) = (tile.width() as usize, tile.height() as usize);
    let (dw, dh) = (dst.width() as usize, dst.height() as usize);
    let span = |x: f32, dx: f32, dy: f32, limit: usize| {
        let a = x + dx.min(0.) + dy.min(0.);
        let b = x + dx.max(0.) + dy.max(0.);
        (
            (a.floor().max(0.) as usize).min(limit),
            (b.ceil().max(0.) as usize).min(limit),
        )
    };
    let (l, r) = span(tr.tx, tr.sx * w as f32, tr.kx * h as f32, dw);
    let (t, b) = span(tr.ty, tr.ky * w as f32, tr.sy * h as f32, dh);
    if l >= r || t >= b || w < 2 || h < 2 {
        return;
    }
    let pixels = dst.data_mut().as_chunks_mut::<4>().0;
    let src = tile.data().as_chunks::<4>().0;
    let unit = 65536.;
    let du = (inv.sx * unit).round() as i64;
    let dv = (inv.ky * unit).round() as i64;
    let x = l as f32 + 0.5;
    for y in t..b {
        let py = y as f32 + 0.5;
        let mut u = ((x * inv.sx + py * inv.kx + inv.tx - 0.5) * unit) as i64;
        let mut v = ((x * inv.ky + py * inv.sy + inv.ty - 0.5) * unit) as i64;
        let [dx, dy] = offset(v as f32 / unit);
        u -= (dx * unit) as i64;
        v -= (dy * unit) as i64;
        for output in &mut pixels[y * dw + l..y * dw + r] {
            let (i, j) = ((u >> 16) as usize, (v >> 16) as usize);
            if i < w - 1 && j < h - 1 {
                let pos = i + j * w;
                let upper = &src[pos..pos + 2];
                let lower = &src[pos + w..pos + w + 2];
                if upper[0][3] | upper[1][3] | lower[0][3] | lower[1][3] != 0 {
                    let (fx, fy) = (((u >> 8) & 255) as u64, ((v >> 8) & 255) as u64);
                    let a = weighted(unpack(upper[0]), unpack(upper[1]), fx);
                    let b = weighted(unpack(lower[0]), unpack(lower[1]), fx);
                    over(weighted(a, b, fy), output);
                }
            }
            u += du;
            v += dv;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_over_and_interpolation_stay_premultiplied() {
        for a in 0..=255u8 {
            let p = [a, a / 3, a / 2, a];
            assert_eq!(pack(unpack(p)), p);
            for b in 0..=255u8 {
                let z = [b / 2, b, b / 7, b];
                let mix = pack(weighted(unpack(p), unpack(z), 124));
                assert!(mix[..3].iter().all(|&x| x <= mix[3]));
                let mut combined = z;
                over(unpack(p), &mut combined);
                for i in 0..4 {
                    let reference = p[i] as f32 + z[i] as f32 * (1. - a as f32 / 255.);
                    assert!((combined[i] as f32 - reference).abs() < 1.01);
                }
                assert!(combined[..3].iter().all(|&x| x <= combined[3]));
            }
        }
    }
}
