//! ShapeKernel color palette helpers (ported from `ColorPalette.cs`).

use picogk::ColorFloat;

fn from_hex_unchecked(hex: &str) -> ColorFloat {
    ColorFloat::from_hex(hex).unwrap_or_else(|e| panic!("Invalid color hex '{hex}': {e}"))
}

pub fn clr_black() -> ColorFloat {
    from_hex_unchecked("#000000")
}
pub fn clr_racing_green() -> ColorFloat {
    from_hex_unchecked("#065c35")
}
pub fn clr_green() -> ColorFloat {
    from_hex_unchecked("#00b800")
}
pub fn clr_billie() -> ColorFloat {
    from_hex_unchecked("#02f70b")
}
pub fn clr_lemongrass() -> ColorFloat {
    from_hex_unchecked("#b8e031")
}
pub fn clr_yellow() -> ColorFloat {
    from_hex_unchecked("#fcd808")
}
pub fn clr_warning() -> ColorFloat {
    from_hex_unchecked("#fc6608")
}
pub fn clr_red() -> ColorFloat {
    from_hex_unchecked("#ff0000")
}
pub fn clr_ruby() -> ColorFloat {
    from_hex_unchecked("#b0002c")
}
pub fn clr_orchid() -> ColorFloat {
    from_hex_unchecked("#c72483")
}
pub fn clr_pitaya() -> ColorFloat {
    from_hex_unchecked("#fa2a88")
}
pub fn clr_bubblegum() -> ColorFloat {
    from_hex_unchecked("#ff66ce")
}
pub fn clr_lavender() -> ColorFloat {
    from_hex_unchecked("#c966ff")
}
pub fn clr_gray() -> ColorFloat {
    from_hex_unchecked("#bdbdbd")
}
pub fn clr_rock() -> ColorFloat {
    from_hex_unchecked("#6b7178")
}
pub fn clr_crystal() -> ColorFloat {
    from_hex_unchecked("#0cc1f7")
}
pub fn clr_frozen() -> ColorFloat {
    from_hex_unchecked("#6de2fc")
}
pub fn clr_blueberry() -> ColorFloat {
    from_hex_unchecked("#4f0dbf")
}
pub fn clr_blue() -> ColorFloat {
    from_hex_unchecked("#4287f5")
}
pub fn clr_toothpaste() -> ColorFloat {
    from_hex_unchecked("#25e6c9")
}

/// Random but reproducible color from an integer seed (C#-style `clrRandom(int)`).
pub fn clr_random_seeded(seed: u64) -> ColorFloat {
    // Simple LCG for deterministic floats in [0, 1).
    let mut state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    let mut next = || {
        state = state
            .wrapping_mul(2862933555777941757)
            .wrapping_add(3037000493);
        // Take high bits for better distribution.
        let v = (state >> 40) as u32;
        v as f32 / u32::MAX as f32
    };
    ColorFloat::random(&mut next)
}

/// Non-reproducible random color (best-effort without external RNG dependency).
pub fn clr_random() -> ColorFloat {
    let seed = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0);
    clr_random_seeded(seed)
}
