//! The overlay's font: our own glyphs for the printable ASCII characters,
//! five pixels wide and nine high (seven above the baseline, two below
//! it), drawn here by hand. `#` is a pixel set; rows top to bottom, split
//! by `/`. [`glyph`] smooths them to ten by eighteen (Scale2x), which
//! rounds the diagonals. Latin letters with marks (ą, é, ü, ...) are those
//! letters with the mark drawn on in the smoothed pixels, so they match.

/// Glyphs from 0x20 (space) to 0x7E (tilde).
const GLYPHS: [&str; 95] = [
    "...../...../...../...../...../...../...../...../.....", // space
    "..#../..#../..#../..#../..#../...../..#../...../.....", // !
    ".#.#./.#.#./...../...../...../...../...../...../.....", // "
    ".#.#./.#.#./#####/.#.#./#####/.#.#./.#.#./...../.....", // #
    "..#../.####/#.#../.###./..#.#/####./..#../...../.....", // $
    "##.../##..#/...#./..#../.#.../#..##/...##/...../.....", // %
    ".##../#..#./#.#../.#.../#.#.#/#..#./.##.#/...../.....", // &
    "..#../..#../...../...../...../...../...../...../.....", // '
    "...#./..#../.#.../.#.../.#.../..#../...#./...../.....", // (
    ".#.../..#../...#./...#./...#./..#../.#.../...../.....", // )
    "...../..#../#.#.#/.###./#.#.#/..#../...../...../.....", // *
    "...../..#../..#../#####/..#../..#../...../...../.....", // +
    "...../...../...../...../...../..#../..#../.#.../.....", // ,
    "...../...../...../#####/...../...../...../...../.....", // -
    "...../...../...../...../...../...../..#../...../.....", // .
    "...../....#/...#./..#../.#.../#..../...../...../.....", // /
    ".###./#...#/#..##/#.#.#/##..#/#...#/.###./...../.....", // 0
    "..#../.##../..#../..#../..#../..#../.###./...../.....", // 1
    ".###./#...#/....#/...#./..#../.#.../#####/...../.....", // 2
    "#####/...#./..#../...#./....#/#...#/.###./...../.....", // 3
    "...#./..##./.#.#./#..#./#####/...#./...#./...../.....", // 4
    "#####/#..../####./....#/....#/#...#/.###./...../.....", // 5
    "..##./.#.../#..../####./#...#/#...#/.###./...../.....", // 6
    "#####/....#/...#./..#../.#.../.#.../.#.../...../.....", // 7
    ".###./#...#/#...#/.###./#...#/#...#/.###./...../.....", // 8
    ".###./#...#/#...#/.####/....#/...#./.##../...../.....", // 9
    "...../...../..#../...../...../..#../...../...../.....", // :
    "...../...../..#../...../...../..#../.#.../...../.....", // ;
    "...#./..#../.#.../#..../.#.../..#../...#./...../.....", // <
    "...../...../#####/...../#####/...../...../...../.....", // =
    ".#.../..#../...#./....#/...#./..#../.#.../...../.....", // >
    ".###./#...#/....#/...#./..#../...../..#../...../.....", // ?
    ".###./#...#/....#/.##.#/#.#.#/#.#.#/.###./...../.....", // @
    ".###./#...#/#...#/#####/#...#/#...#/#...#/...../.....", // A
    "####./#...#/#...#/####./#...#/#...#/####./...../.....", // B
    ".###./#...#/#..../#..../#..../#...#/.###./...../.....", // C
    "###../#..#./#...#/#...#/#...#/#..#./###../...../.....", // D
    "#####/#..../#..../####./#..../#..../#####/...../.....", // E
    "#####/#..../#..../####./#..../#..../#..../...../.....", // F
    ".###./#...#/#..../#.###/#...#/#...#/.####/...../.....", // G
    "#...#/#...#/#...#/#####/#...#/#...#/#...#/...../.....", // H
    ".###./..#../..#../..#../..#../..#../.###./...../.....", // I
    "..###/...#./...#./...#./...#./#..#./.##../...../.....", // J
    "#...#/#..#./#.#../##.../#.#../#..#./#...#/...../.....", // K
    "#..../#..../#..../#..../#..../#..../#####/...../.....", // L
    "#...#/##.##/#.#.#/#.#.#/#...#/#...#/#...#/...../.....", // M
    "#...#/#...#/##..#/#.#.#/#..##/#...#/#...#/...../.....", // N
    ".###./#...#/#...#/#...#/#...#/#...#/.###./...../.....", // O
    "####./#...#/#...#/####./#..../#..../#..../...../.....", // P
    ".###./#...#/#...#/#...#/#.#.#/#..#./.##.#/...../.....", // Q
    "####./#...#/#...#/####./#.#../#..#./#...#/...../.....", // R
    ".####/#..../#..../.###./....#/....#/####./...../.....", // S
    "#####/..#../..#../..#../..#../..#../..#../...../.....", // T
    "#...#/#...#/#...#/#...#/#...#/#...#/.###./...../.....", // U
    "#...#/#...#/#...#/#...#/#...#/.#.#./..#../...../.....", // V
    "#...#/#...#/#...#/#.#.#/#.#.#/#.#.#/.#.#./...../.....", // W
    "#...#/#...#/.#.#./..#../.#.#./#...#/#...#/...../.....", // X
    "#...#/#...#/#...#/.#.#./..#../..#../..#../...../.....", // Y
    "#####/....#/...#./..#../.#.../#..../#####/...../.....", // Z
    ".###./.#.../.#.../.#.../.#.../.#.../.###./...../.....", // [
    "...../#..../.#.../..#../...#./....#/...../...../.....", // backslash
    ".###./...#./...#./...#./...#./...#./.###./...../.....", // ]
    "..#../.#.#./#...#/...../...../...../...../...../.....", // ^
    "...../...../...../...../...../...../#####/...../.....", // _
    ".#.../..#../...../...../...../...../...../...../.....", // `
    "...../...../.###./....#/.####/#...#/.####/...../.....", // a
    "#..../#..../#.##./##..#/#...#/#...#/####./...../.....", // b
    "...../...../.###./#..../#..../#...#/.###./...../.....", // c
    "....#/....#/.##.#/#..##/#...#/#...#/.####/...../.....", // d
    "...../...../.###./#...#/#####/#..../.###./...../.....", // e
    "..##./.#..#/.#.../###../.#.../.#.../.#.../...../.....", // f
    "...../...../.####/#...#/#...#/#...#/.####/....#/.###.", // g
    "#..../#..../#.##./##..#/#...#/#...#/#...#/...../.....", // h
    "..#../...../.##../..#../..#../..#../.###./...../.....", // i
    "...#./...../..##./...#./...#./...#./...#./#..#./.##..", // j
    "#..../#..../#..#./#.#../##.../#.#../#..#./...../.....", // k
    ".##../..#../..#../..#../..#../..#../.###./...../.....", // l
    "...../...../##.#./#.#.#/#.#.#/#.#.#/#.#.#/...../.....", // m
    "...../...../#.##./##..#/#...#/#...#/#...#/...../.....", // n
    "...../...../.###./#...#/#...#/#...#/.###./...../.....", // o
    "...../...../####./#...#/#...#/#...#/####./#..../#....", // p
    "...../...../.####/#...#/#...#/#...#/.####/....#/....#", // q
    "...../...../#.##./##..#/#..../#..../#..../...../.....", // r
    "...../...../.###./#..../.###./....#/####./...../.....", // s
    ".#.../.#.../###../.#.../.#.../.#..#/..##./...../.....", // t
    "...../...../#...#/#...#/#...#/#..##/.##.#/...../.....", // u
    "...../...../#...#/#...#/#...#/.#.#./..#../...../.....", // v
    "...../...../#...#/#...#/#.#.#/#.#.#/.#.#./...../.....", // w
    "...../...../#...#/.#.#./..#../.#.#./#...#/...../.....", // x
    "...../...../#...#/#...#/#...#/#...#/.####/....#/.###.", // y
    "...../...../#####/...#./..#../.#.../#####/...../.....", // z
    "...#./..#../..#../.#.../..#../..#../...#./...../.....", // {
    "..#../..#../..#../..#../..#../..#../..#../...../.....", // |
    ".#.../..#../..#../...#./..#../..#../.#.../...../.....", // }
    "...../...../.#.../#.#.#/...#./...../...../...../.....", // ~
];

/// Glyphs drawn by hand outside ASCII: letters a mark cannot be put on
/// (Ł, ł, ß, the dotless ı) and the punctuation the translations use.
const EXTRA: [(char, &str); 15] = [
    ('Ł', "#..../#..../#.#../##.../#..../#..../#####/...../....."),
    ('ł', ".##../..#../..#.#/..##./.##../..#../.###./...../....."),
    ('ß', ".##../#..#./#..#./#.##./#...#/#...#/#.##./#..../....."),
    ('ı', "...../...../.##../..#../..#../..#../.###./...../....."),
    ('¿', "..#../...../..#../..#../.#.../#...#/.###./...../....."),
    ('¡', "..#../...../..#../..#../..#../..#../..#../...../....."),
    ('×', "...../...../#...#/.#.#./..#../.#.#./#...#/...../....."),
    ('–', "...../...../...../####./...../...../...../...../....."),
    ('—', "...../...../...../#####/...../...../...../...../....."),
    ('‘', "...#./..#../..#../...../...../...../...../...../....."),
    ('’', "..#../..#../.#.../...../...../...../...../...../....."),
    ('“', ".#.#./#.#../#.#../...../...../...../...../...../....."),
    ('”', ".#.#./.#.#./#.#../...../...../...../...../...../....."),
    ('„', "...../...../...../...../...../.#.#./.#.#./#.#../....."),
    ('…', "...../...../...../...../...../...../#.#.#/...../....."),
];

/// A mark put on a letter, drawn in the smoothed glyph's pixels: three
/// rows, above the letter or below its baseline.
#[derive(Clone, Copy, Debug)]
enum Mark {
    Acute,
    Grave,
    Circumflex,
    Caron,
    Diaeresis,
    Dot,
    Tilde,
    Breve,
    Ring,
    Ogonek,
    Cedilla,
}

impl Mark {
    fn rows(self) -> [&'static str; 3] {
        match self {
            Mark::Acute => ["......##..", ".....##...", "....##...."],
            Mark::Grave => ["..##......", "...##.....", "....##...."],
            Mark::Circumflex => ["....##....", "...####...", "..##..##.."],
            Mark::Caron => ["..##..##..", "...####...", "....##...."],
            Mark::Diaeresis => ["..........", "..##..##..", "..##..##.."],
            Mark::Dot => ["..........", "....##....", "....##...."],
            Mark::Tilde => ["..........", "..###..##.", ".##..###.."],
            Mark::Breve => ["..........", "..##..##..", "...####..."],
            Mark::Ring => ["...####...", "...#..#...", "...####..."],
            Mark::Ogonek => ["......##..", ".....##...", "......###."],
            Mark::Cedilla => ["....##....", ".....##...", "...###...."],
        }
    }

    fn below(self) -> bool {
        matches!(self, Mark::Ogonek | Mark::Cedilla)
    }
}

/// A letter with a mark, as the ASCII letter (or dotless ı) it is drawn on
/// and the mark.
fn compose(c: char) -> Option<(char, Mark)> {
    use Mark::*;
    Some(match c {
        'À' => ('A', Grave),
        'Á' => ('A', Acute),
        'Â' => ('A', Circumflex),
        'Ã' => ('A', Tilde),
        'Ä' => ('A', Diaeresis),
        'Å' => ('A', Ring),
        'Ą' => ('A', Ogonek),
        'Ç' => ('C', Cedilla),
        'Ć' => ('C', Acute),
        'Č' => ('C', Caron),
        'È' => ('E', Grave),
        'É' => ('E', Acute),
        'Ê' => ('E', Circumflex),
        'Ë' => ('E', Diaeresis),
        'Ę' => ('E', Ogonek),
        'Ě' => ('E', Caron),
        'Ğ' => ('G', Breve),
        'Ì' => ('I', Grave),
        'Í' => ('I', Acute),
        'Î' => ('I', Circumflex),
        'Ï' => ('I', Diaeresis),
        'İ' => ('I', Dot),
        'Ñ' => ('N', Tilde),
        'Ń' => ('N', Acute),
        'Ò' => ('O', Grave),
        'Ó' => ('O', Acute),
        'Ô' => ('O', Circumflex),
        'Õ' => ('O', Tilde),
        'Ö' => ('O', Diaeresis),
        'Ś' => ('S', Acute),
        'Ş' => ('S', Cedilla),
        'Š' => ('S', Caron),
        'Ù' => ('U', Grave),
        'Ú' => ('U', Acute),
        'Û' => ('U', Circumflex),
        'Ü' => ('U', Diaeresis),
        'Ý' => ('Y', Acute),
        'Ź' => ('Z', Acute),
        'Ż' => ('Z', Dot),
        'Ž' => ('Z', Caron),
        'à' => ('a', Grave),
        'á' => ('a', Acute),
        'â' => ('a', Circumflex),
        'ã' => ('a', Tilde),
        'ä' => ('a', Diaeresis),
        'å' => ('a', Ring),
        'ą' => ('a', Ogonek),
        'ç' => ('c', Cedilla),
        'ć' => ('c', Acute),
        'č' => ('c', Caron),
        'è' => ('e', Grave),
        'é' => ('e', Acute),
        'ê' => ('e', Circumflex),
        'ë' => ('e', Diaeresis),
        'ę' => ('e', Ogonek),
        'ě' => ('e', Caron),
        'ğ' => ('g', Breve),
        'ì' => ('ı', Grave),
        'í' => ('ı', Acute),
        'î' => ('ı', Circumflex),
        'ï' => ('ı', Diaeresis),
        'ñ' => ('n', Tilde),
        'ń' => ('n', Acute),
        'ò' => ('o', Grave),
        'ó' => ('o', Acute),
        'ô' => ('o', Circumflex),
        'õ' => ('o', Tilde),
        'ö' => ('o', Diaeresis),
        'ś' => ('s', Acute),
        'ş' => ('s', Cedilla),
        'š' => ('s', Caron),
        'ù' => ('u', Grave),
        'ú' => ('u', Acute),
        'û' => ('u', Circumflex),
        'ü' => ('u', Diaeresis),
        'ý' => ('y', Acute),
        'ÿ' => ('y', Diaeresis),
        'ź' => ('z', Acute),
        'ż' => ('z', Dot),
        'ž' => ('z', Caron),
        _ => return None,
    })
}

/// A glyph's size before smoothing.
pub(crate) const WIDTH: usize = 5;
pub(crate) const HEIGHT: usize = 9;
/// Smoothed rows a glyph has above its cell, for a capital's mark; the
/// row's spacing above the cell takes them.
pub(crate) const ABOVE: usize = 4;

/// Whether the font draws `c` itself; what it does not is drawn by the
/// system's font.
pub(crate) fn has(c: char) -> bool {
    (' '..='~').contains(&c) || compose(c).is_some() || EXTRA.iter().any(|&(e, _)| e == c)
}

fn parse(text: &str) -> [u8; HEIGHT] {
    let mut out = [0u8; HEIGHT];
    for (row, text) in text.split('/').enumerate().take(HEIGHT) {
        out[row] = text
            .bytes()
            .fold(0, |bits, b| (bits << 1) | u8::from(b == b'#'));
    }
    out
}

/// The glyph of `c` as rows of bits (bit 4 the left column), a box for
/// what the font does not have.
fn rows(c: char) -> [u8; HEIGHT] {
    if (' '..='~').contains(&c) {
        return parse(GLYPHS[(c as u32 - 0x20) as usize]);
    }
    match EXTRA.iter().find(|&&(e, _)| e == c) {
        Some(&(_, text)) => parse(text),
        None => [0x1F, 0x11, 0x11, 0x11, 0x11, 0x11, 0x1F, 0, 0],
    }
}

/// The glyph of `c` smoothed to twice its size: `ABOVE` rows over the
/// cell, then `2 * HEIGHT` rows of `2 * WIDTH` pixels, true where set.
pub(crate) fn glyph(c: char) -> [[bool; 2 * WIDTH]; ABOVE + 2 * HEIGHT] {
    let Some((base, mark)) = compose(c) else {
        return smooth(rows(c));
    };
    let rows = rows(base);
    let mut out = smooth(rows);
    let top = mark_top(rows, mark);
    for (row, text) in mark.rows().iter().enumerate() {
        for (x, b) in text.bytes().enumerate() {
            out[top + row][x] |= b == b'#';
        }
    }
    out
}

/// The smoothed row a mark's first row goes in. Above a small letter the
/// mark takes the cell's top rows, which it leaves empty; above a capital,
/// the rows over the cell. A row stays empty between mark and letter.
fn mark_top(rows: [u8; HEIGHT], mark: Mark) -> usize {
    if mark.below() {
        ABOVE + 14
    } else if rows[0] == 0 && rows[1] == 0 {
        ABOVE
    } else {
        0
    }
}

fn smooth(rows: [u8; HEIGHT]) -> [[bool; 2 * WIDTH]; ABOVE + 2 * HEIGHT] {
    let at = |x: isize, y: isize| {
        (0..WIDTH as isize).contains(&x)
            && (0..HEIGHT as isize).contains(&y)
            && rows[y as usize] >> (WIDTH as isize - 1 - x) & 1 != 0
    };
    let mut out = [[false; 2 * WIDTH]; ABOVE + 2 * HEIGHT];
    for y in 0..HEIGHT as isize {
        for x in 0..WIDTH as isize {
            // Scale2x: each pixel becomes four, a corner taking the colour
            // of the two neighbours beside it when those agree and the two
            // across disagree.
            let p = at(x, y);
            let (up, left, right, down) = (at(x, y - 1), at(x - 1, y), at(x + 1, y), at(x, y + 1));
            let e0 = if left == up && left != down && up != right {
                up
            } else {
                p
            };
            let e1 = if up == right && up != left && right != down {
                right
            } else {
                p
            };
            let e2 = if down == left && down != right && left != up {
                left
            } else {
                p
            };
            let e3 = if right == down && right != up && down != left {
                down
            } else {
                p
            };
            let (ox, oy) = (2 * x as usize, ABOVE + 2 * y as usize);
            out[oy][ox] = e0;
            out[oy][ox + 1] = e1;
            out[oy + 1][ox] = e2;
            out[oy + 1][ox + 1] = e3;
        }
    }
    out
}

/// Rasterises a non-ASCII Unicode character into a `width_px` x `height_px`
/// greyscale coverage mask (0..=255) using Windows GDI, cached per character
/// and size. Returns `None` on non-Windows targets or if GDI setup fails.
pub(super) fn rasterize_unicode(
    c: char,
    width_px: u32,
    height_px: u32,
    traditional_cjk: bool,
) -> Option<Vec<u8>> {
    #[cfg(windows)]
    {
        windows_gdi::rasterize(c, width_px, height_px, traditional_cjk)
    }
    #[cfg(not(windows))]
    {
        let _ = (c, width_px, height_px, traditional_cjk);
        None
    }
}

#[cfg(windows)]
mod windows_gdi {
    use std::collections::HashMap;
    use std::ffi::c_void;
    use std::sync::{Mutex, OnceLock};

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_pels_per_meter: i32,
        y_pels_per_meter: i32,
        clr_used: u32,
        clr_important: u32,
    }

    #[repr(C)]
    struct BitmapInfo {
        header: BitmapInfoHeader,
        colors: [u32; 1],
    }

    #[repr(C)]
    struct GdiSize {
        cx: i32,
        cy: i32,
    }

    #[link(name = "gdi32")]
    unsafe extern "system" {
        fn CreateCompatibleDC(hdc: *mut c_void) -> *mut c_void;
        fn DeleteDC(hdc: *mut c_void) -> i32;
        fn CreateDIBSection(
            hdc: *mut c_void,
            info: *const BitmapInfo,
            usage: u32,
            bits: *mut *mut c_void,
            section: *mut c_void,
            offset: u32,
        ) -> *mut c_void;
        fn SelectObject(hdc: *mut c_void, object: *mut c_void) -> *mut c_void;
        fn DeleteObject(object: *mut c_void) -> i32;
        #[allow(clippy::too_many_arguments)]
        fn CreateFontW(
            height: i32,
            width: i32,
            escapement: i32,
            orientation: i32,
            weight: i32,
            italic: u32,
            underline: u32,
            strikeout: u32,
            charset: u32,
            out_precision: u32,
            clip_precision: u32,
            quality: u32,
            pitch_and_family: u32,
            face: *const u16,
        ) -> *mut c_void;
        fn SetBkMode(hdc: *mut c_void, mode: i32) -> i32;
        fn SetTextColor(hdc: *mut c_void, color: u32) -> u32;
        fn TextOutW(hdc: *mut c_void, x: i32, y: i32, text: *const u16, count: i32) -> i32;
        fn GetTextExtentPoint32W(hdc: *mut c_void, text: *const u16, count: i32, size: *mut GdiSize) -> i32;
        fn GetTextFaceW(hdc: *mut c_void, count: i32, face: *mut u16) -> i32;
        fn GdiFlush() -> i32;
    }

    const TRANSPARENT: i32 = 1;
    const ANTIALIASED_QUALITY: u32 = 4;
    const FW_NORMAL: i32 = 400;

    fn installed(families: &[&str]) -> Vec<u16> {
        let wide = |name: &str| name.encode_utf16().chain([0]).collect::<Vec<u16>>();
        // SAFETY: self-owned DC and font objects, deleted before returning.
        let found = unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return wide(families[0]);
            }
            let found = families.iter().copied().find(|family| {
                let asked = wide(family);
                let font = CreateFontW(-16, 0, 0, 0, FW_NORMAL, 0, 0, 0, 1, 0, 0, 0, 0, asked.as_ptr());
                if font.is_null() {
                    return false;
                }
                let old = SelectObject(dc, font);
                if old.is_null() {
                    DeleteObject(font);
                    return false;
                }
                let mut got = [0u16; 64];
                let len = GetTextFaceW(dc, got.len() as i32, got.as_mut_ptr());
                SelectObject(dc, old);
                DeleteObject(font);
                let len = usize::try_from(len).unwrap_or(0).min(got.len());
                let got = String::from_utf16_lossy(&got[..len]);
                got.trim_end_matches('\0').eq_ignore_ascii_case(family)
            });
            DeleteDC(dc);
            found
        };
        wide(found.unwrap_or(families[0]))
    }

    fn face_for(c: char, traditional_cjk: bool) -> &'static [u16] {
        static LATIN: OnceLock<Vec<u16>> = OnceLock::new();
        static CJK_SC: OnceLock<Vec<u16>> = OnceLock::new();
        static CJK_TC: OnceLock<Vec<u16>> = OnceLock::new();
        if larp_core::i18n::char_width(c) == 2 {
            if traditional_cjk {
                CJK_TC.get_or_init(|| installed(&["Microsoft JhengHei UI", "Microsoft JhengHei", "Microsoft YaHei UI"]))
            } else {
                CJK_SC.get_or_init(|| installed(&["Microsoft YaHei UI", "Microsoft YaHei", "SimHei"]))
            }
        } else {
            LATIN.get_or_init(|| installed(&["Consolas", "Segoe UI", "Tahoma"]))
        }
    }

    type CacheKey = (char, u32, u32, bool);

    pub(super) fn rasterize(
        c: char,
        width_px: u32,
        height_px: u32,
        traditional_cjk: bool,
    ) -> Option<Vec<u8>> {
        if width_px == 0 || height_px == 0 {
            return None;
        }
        static CACHE: OnceLock<Mutex<HashMap<CacheKey, Vec<u8>>>> = OnceLock::new();
        let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
        let key = (c, width_px, height_px, traditional_cjk);
        if let Some(hit) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&key) {
            return Some(hit.clone());
        }

        let face = face_for(c, traditional_cjk);
        let mut utf16 = [0u16; 2];
        let units = c.encode_utf16(&mut utf16);
        let count = units.len() as i32;

        // Font height slightly below cell height so ascenders/descenders fit cleanly.
        let font_px = ((height_px as f32 * 0.88).round() as i32).max(8);

        let info = BitmapInfo {
            header: BitmapInfoHeader {
                size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                width: width_px as i32,
                height: -(height_px as i32),
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                x_pels_per_meter: 0,
                y_pels_per_meter: 0,
                clr_used: 0,
                clr_important: 0,
            },
            colors: [0],
        };

        let mut alpha = Vec::new();
        // SAFETY: DC, DIB section, and font are owned by this call and released before return.
        let ok = unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            if dc.is_null() {
                return None;
            }
            let mut bits_ptr: *mut c_void = std::ptr::null_mut();
            let bmp = CreateDIBSection(dc, &info, 0, &mut bits_ptr, std::ptr::null_mut(), 0);
            if bmp.is_null() || bits_ptr.is_null() {
                if !bmp.is_null() {
                    DeleteObject(bmp);
                }
                DeleteDC(dc);
                return None;
            }
            let old_bmp = SelectObject(dc, bmp);
            let font = CreateFontW(-font_px, 0, 0, 0, FW_NORMAL, 0, 0, 0, 1, 0, 0, ANTIALIASED_QUALITY, 0, face.as_ptr());
            if font.is_null() {
                SelectObject(dc, old_bmp);
                DeleteObject(bmp);
                DeleteDC(dc);
                return None;
            }
            let old_font = SelectObject(dc, font);

            let total = (width_px * height_px) as usize;
            std::ptr::write_bytes(bits_ptr.cast::<u32>(), 0, total);
            SetBkMode(dc, TRANSPARENT);
            SetTextColor(dc, 0x00FF_FFFF);

            let mut extent = GdiSize { cx: 0, cy: 0 };
            GetTextExtentPoint32W(dc, units.as_ptr(), count, &mut extent);
            let x = ((width_px as i32 - extent.cx) / 2).max(0);
            let y = ((height_px as i32 - extent.cy) / 2).max(0);
            TextOutW(dc, x, y, units.as_ptr(), count);
            GdiFlush();

            let raw = std::slice::from_raw_parts(bits_ptr.cast::<u32>(), total);
            alpha.reserve(total);
            for &pixel in raw {
                let r = (pixel >> 16) & 0xFF;
                let g = (pixel >> 8) & 0xFF;
                let b = pixel & 0xFF;
                let lum = ((r + 2 * g + b) / 4) as u8;
                alpha.push(lum);
            }

            SelectObject(dc, old_font);
            DeleteObject(font);
            SelectObject(dc, old_bmp);
            DeleteObject(bmp);
            DeleteDC(dc);
            true
        };

        if !ok {
            return None;
        }
        cache.lock().unwrap_or_else(|e| e.into_inner()).insert(key, alpha.clone());
        Some(alpha)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every letter and sign the Latin-script translations use is drawn by
    /// this font, not left to the system's.
    #[test]
    fn latin_translations_need_no_system_font() {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../locales");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            if path.extension().is_none_or(|e| e != "json") || name.starts_with("zh") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            let missing: String = text.chars().filter(|&c| !c.is_control() && !has(c)).collect();
            assert!(missing.is_empty(), "{name}: not drawn by the overlay font: {missing}");
        }
    }

    /// A mark above a letter leaves an empty row between itself and it.
    #[test]
    fn marks_above_do_not_touch_their_letters() {
        for code in 0xC0..0x180 {
            let Some((base, mark)) = char::from_u32(code).and_then(compose) else {
                continue;
            };
            if mark.below() {
                continue;
            }
            let letter = smooth(rows(base));
            let gap = mark_top(rows(base), mark) + 3;
            assert!(letter[gap].iter().all(|&p| !p), "{base} under {mark:?}: no empty row");
        }
    }

    #[test]
    #[ignore = "prints the glyphs to look at"]
    fn print_glyphs() {
        for c in "Zażółć gęślą jaźń ŻÓŁĆ ŚĆŃ ĄĘ Łł ÄÖÜß éèêàç ñãõ ğİıŞş ¿×—„”’…".chars() {
            println!("{c}");
            for row in glyph(c) {
                println!("{}", row.iter().map(|&p| if p { '#' } else { '.' }).collect::<String>());
            }
        }
    }
}
