//! Top-down DIBs. The only pixels read back are LUMI's own memory buffers.
use super::wide;
use std::{
    ffi::c_void,
    mem::{size_of, zeroed},
    ptr::null_mut,
};
use tiny_skia::Pixmap;
use windows_sys::Win32::{Foundation::*, Graphics::Gdi::*, UI::WindowsAndMessaging::*};

pub struct Surface {
    pub dc: HDC,
    bitmap: HBITMAP,
    previous: HGDIOBJ,
    bits: *mut u32,
    pub width: i32,
    pub height: i32,
}
impl Surface {
    pub fn new(width: i32, height: i32) -> Result<Self, &'static str> {
        if !(1..=8192).contains(&width) || !(1..=8192).contains(&height) {
            return Err("绘制尺寸超出范围。");
        }
        // SAFETY: new memory DC. A negative height requests top-down rows,
        // 32 bits per pixel guarantees no extra row padding.
        unsafe {
            let dc = CreateCompatibleDC(null_mut());
            if dc.is_null() {
                return Err("Windows 暂时无法创建绘图设备。");
            }
            let mut info: BITMAPINFO = zeroed();
            info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            info.bmiHeader.biWidth = width;
            info.bmiHeader.biHeight = -height;
            info.bmiHeader.biPlanes = 1;
            info.bmiHeader.biBitCount = 32;
            info.bmiHeader.biCompression = BI_RGB;
            let mut pixels: *mut c_void = null_mut();
            let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut pixels, null_mut(), 0);
            if bitmap.is_null() || pixels.is_null() {
                DeleteDC(dc);
                return Err("无法创建本地像素缓冲区。");
            }
            let previous = SelectObject(dc, bitmap);
            if previous.is_null() {
                DeleteObject(bitmap);
                DeleteDC(dc);
                return Err("无法选入位图。");
            }
            Ok(Self {
                dc,
                bitmap,
                previous,
                bits: pixels.cast(),
                width,
                height,
            })
        }
    }
    pub fn copy(&mut self, source: &Pixmap) {
        assert_eq!(
            (source.width(), source.height()),
            (self.width as u32, self.height as u32)
        );
        self.copy_at(source, 0);
    }
    /// Replace a top-aligned rectangle of our own memory DIB. Finish pending
    /// GDI operations on this thread before mixing CPU and GDI writes.
    pub fn copy_at(&mut self, source: &Pixmap, left: usize) {
        let w = source.width() as usize;
        assert!(left + w <= self.width as usize && source.height() <= self.height as u32);
        // Both tiny-skia and UpdateLayeredWindow use premultiplied alpha.
        // The only conversion is red/blue byte order.
        let pixels = unsafe {
            GdiFlush();
            std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize)
        };
        for (row, src) in pixels
            .chunks_exact_mut(self.width as usize)
            .zip(source.pixels().chunks_exact(w))
        {
            for (to, from) in row[left..left + w].iter_mut().zip(src) {
                *to = u32::from_le_bytes([from.blue(), from.green(), from.red(), from.alpha()]);
            }
        }
    }
    pub fn layer(&self, hwnd: HWND, x: i32, y: i32) -> bool {
        self.layer_alpha(hwnd, x, y, 255)
    }
    /// GDI's ClearType writer doesn't preserve alpha. This rectangle must
    /// be wholly inside the solid white text bed of the speech balloon.
    pub fn seal_text(&mut self, r: RECT) {
        unsafe {
            GdiFlush();
            let bits =
                std::slice::from_raw_parts_mut(self.bits, (self.width * self.height) as usize);
            for y in r.top.max(0)..r.bottom.min(self.height) {
                for x in r.left.max(0)..r.right.min(self.width) {
                    bits[(y * self.width + x) as usize] |= 0xff00_0000;
                }
            }
        }
    }
    pub fn layer_alpha(&self, hwnd: HWND, x: i32, y: i32, opacity: u8) -> bool {
        let xy = POINT { x, y };
        let origin = POINT { x: 0, y: 0 };
        let extent = SIZE {
            cx: self.width,
            cy: self.height,
        };
        let alpha = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: opacity,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        // SAFETY: this DC and its bitmap are selected and live, and all
        // position and blend arguments remain valid until return.
        unsafe {
            UpdateLayeredWindow(
                hwnd,
                null_mut(),
                &xy,
                &extent,
                self.dc,
                &origin,
                0,
                &alpha,
                ULW_ALPHA,
            ) != 0
        }
    }
    pub fn png(&self, path: &std::path::Path, opaque: bool) -> Result<(), String> {
        let mut p = Pixmap::new(self.width as u32, self.height as u32).ok_or("图片尺寸无效")?;
        // GDI writes RGB text with an undefined alpha byte in opaque DIBs.
        let words = unsafe {
            GdiFlush();
            std::slice::from_raw_parts(self.bits, (self.width * self.height) as usize)
        };
        for (word, out) in words.iter().zip(p.data_mut().as_chunks_mut::<4>().0) {
            let [b, g, r, a] = word.to_le_bytes();
            out.copy_from_slice(&[r, g, b, if opaque { 255 } else { a }]);
        }
        p.save_png(path).map_err(|e| e.to_string())
    }
}
impl Drop for Surface {
    fn drop(&mut self) {
        unsafe {
            SelectObject(self.dc, self.previous);
            DeleteObject(self.bitmap);
            DeleteDC(self.dc);
        }
    }
}

pub struct Font(pub HFONT);
impl Font {
    pub fn new(px: i32, bold: bool, latin: bool) -> Self {
        let family = wide(if latin {
            "Segoe UI"
        } else {
            "Microsoft YaHei UI"
        });
        Self(unsafe {
            CreateFontW(
                -px,
                0,
                0,
                0,
                if bold { 700 } else { 400 },
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                OUT_DEFAULT_PRECIS as u32,
                CLIP_DEFAULT_PRECIS as u32,
                CLEARTYPE_QUALITY as u32,
                DEFAULT_PITCH as u32,
                family.as_ptr(),
            )
        })
    }
}
impl Drop for Font {
    fn drop(&mut self) {
        unsafe {
            DeleteObject(self.0);
        }
    }
}

#[derive(Default)]
pub struct Fonts(std::collections::HashMap<(i32, bool, bool), Font>);
pub fn colorref(rgb: u32) -> u32 {
    (rgb & 0xff00) | ((rgb & 0xff) << 16) | ((rgb >> 16) & 0xff)
}

pub struct Label {
    pub text: String,
    pub box_: [f32; 4],
    pub px: f32,
    pub color: u32,
    pub bold: bool,
    pub flags: u32,
}
impl Fonts {
    pub fn paint(&mut self, dc: HDC, scale: f32, labels: &[Label]) {
        unsafe {
            SetBkMode(dc, TRANSPARENT as i32);
        }
        for l in labels {
            let [x, y, w, h] = l.box_;
            let to_px = |v: f32| (scale * v).round() as i32;
            let mut rect = RECT {
                left: to_px(x),
                top: to_px(y),
                right: to_px(x + w),
                bottom: to_px(y + h),
            };
            let px = to_px(l.px);
            let latin = l.text.is_ascii();
            let font = self
                .0
                .entry((px, l.bold, latin))
                .or_insert_with(|| Font::new(px, l.bold, latin));
            let text = wide(&l.text);
            // SAFETY: no DT_MODIFYSTRING. Text is UTF-16 and the previously
            // selected font is restored before the cache can be dropped.
            unsafe {
                let old = SelectObject(dc, font.0);
                SetTextColor(dc, colorref(l.color));
                DrawTextW(
                    dc,
                    text.as_ptr(),
                    (text.len() - 1) as i32,
                    &mut rect,
                    l.flags | DT_NOPREFIX,
                );
                SelectObject(dc, old);
            }
        }
        unsafe {
            GdiFlush();
        }
    }
}
