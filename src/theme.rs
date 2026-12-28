//! Dark palette is the reference. Keep flag and map artwork intact.
pub fn light() -> bool {
    crate::config::get().appearance.light
}
pub fn fill(c: u32) -> u32 {
    if light() {
        paper(c)
    } else {
        c
    }
}
pub fn ink(c: u32) -> u32 {
    if light() {
        print_color(c)
    } else {
        c
    }
}
fn paper(c: u32) -> u32 {
    match c {
        0x11151e | 0x111720 | 0x111822 | 0x11151b | 0x101822 | 0x10232a => 0xf6f8fc,
        0x1b2028 | 0x192331 | 0x1b2431 | 0x1a232f | 0x1b2533 | 0x182330 | 0x18212e | 0x202c3b => {
            0xffffff
        }
        0x293443 | 0x293342 | 0x222d3b | 0x354151 | 0x2d3b4d | 0x30363f | 0x29303c | 0x354153
        | 0x2a3644 | 0x2a3442 | 0x394659 => 0xd3deea,
        0x51657c => 0x869ab2,
        0x39404a => 0x778698,
        0x42645f => 0x94bab4,
        0xdde4ee => 0xffffff,
        0x20433f | 0x2b4947 | 0x203b39 | 0x29413f | 0x28514a => 0xcceee8,
        0x25445c | 0x244662 | 0x1d3448 | 0x233d55 => 0xd4eafa,
        0x182331 | 0x253a4a | 0x1a2634 | 0x28394a | 0x263344 | 0x202935 | 0x2a3749 | 0x202b39
        | 0x203547 => 0xe6edf6,
        0x22403f => 0xc3eae2,
        0x38271e => 0xffe6cf,
        0x6ce1c4 | 0x49b9a2 | 0x5ee6c4 | 0x62e3be => 0x007864,
        0x94ecda | 0x90f4d8 => 0x006555,
        0x589289 => 0x577975,
        0x8bcbff => 0x2679b8,
        0xc2a8ff => 0x805ac6,
        0xff8274 | 0xff9486 | 0xff796b => 0xce483a,
        _ => c,
    }
}
fn print_color(c: u32) -> u32 {
    match c {
        0x11151b | 0x10232a | 0x11151e | 0x111720 => 0xffffff,
        0xdde4ee | 0xf3f6fb | 0xcad6e5 | 0xffffff => 0x15233a,
        0xa0adbf | 0xa8b1bd | 0xa1b1c7 | 0xa3b4ca => 0x495d75,
        0x6ce1c4 | 0x5ee6c4 | 0x62e3be | 0x56f59d | 0x94ecda | 0x90f4d8 | 0x49b9a2 => 0x006450,
        0x8bcbff => 0x115991,
        0xc2a8ff => 0x65439b,
        0xff8274 | 0xff9486 | 0xff796b | 0xd79c90 => 0xac3126,
        0xffcb70 | 0xff9f58 | 0xffc270 | 0xffbe5b | 0xffc15d | 0xff963e => 0x894400,
        _ => c,
    }
}
#[test]
fn light_contrast() {
    fn lum(c: u32) -> f64 {
        let channel = |shift: u32| {
            let v = f64::from((c >> shift) & 255) / 255.;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0) + 0.05
    }
    for fg in [0xdde4ee, 0xa0adbf, 0x6ce1c4, 0x8bcbff, 0xff8274, 0xffcb70] {
        for bg in [0x11151b, 0x192331, 0x25445c] {
            assert!(
                lum(paper(bg)) / lum(print_color(fg)) >= 4.5,
                "{fg:x} on {bg:x}"
            );
        }
    }
    assert!(lum(print_color(0x11151b)) / lum(paper(0x6ce1c4)) >= 4.5);
}
