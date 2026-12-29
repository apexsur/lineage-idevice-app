//! The palette and type: Harpia, apex.sur's design language.
use gpui::{rgb, rgba, Hsla};

/// Harpia's type is Inter. Until the app carries it: the Mac's own typeface,
/// which is close to it, and elsewhere the one in assets/fonts.
#[cfg(target_os = "macos")]
pub const SANS: &str = ".SystemUIFont";
#[cfg(not(target_os = "macos"))]
pub const SANS: &str = "Source Sans 3";
pub const MONO: &str = "JetBrains Mono";

/// An opaque color, 0xRRGGBB.
pub fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

/// A color with alpha, 0xRRGGBBAA.
pub fn ca(hex: u32) -> Hsla {
    rgba(hex).into()
}

// Harpia, dark: steel under one light (https://github.com/apexsur/harpia, tokens.json).
// Raised things can be pressed, sunken things take something in, bright things are on.
/// The page, and its top, where the light falls.
pub const WINDOW: u32 = 0x0f1317;
pub const PAGE_LIGHT: u32 = 0x2a323a;
pub const TITLE: u32 = 0xf4f7fa;
pub const SUBTITLE: u32 = 0xaeb9c4;
pub const TEXT: u32 = 0xf4f7fa;
pub const MUTED: u32 = 0x8492a0;
pub const FAINT: u32 = 0xaeb9c4;
pub const LINE: u32 = 0x4c5661;
/// A plate: holds content.
pub const PANEL: u32 = 0x23292f;
pub const PANEL_LINE: u32 = 0x3b444d;
/// What lies sunken: lists, logs, menus.
pub const CONTAINER: u32 = 0x1b2026;
/// A button at rest, and under the pointer.
pub const RAISED: u32 = 0x2a3037;
pub const GROOVE: u32 = 0x3b444d;
/// The chosen row.
pub const CHOSEN: u32 = 0x36414c;
/// Focus rings and progress.
pub const BLUE: u32 = 0x9fbadb;
pub const RED: u32 = 0xd98a85;
pub const GREEN: u32 = 0x9dbfb0;
pub const AMBER: u32 = 0xd2b06c;
/// Lit steel, from the light to its far end, and the text on it.
pub const LIT_START: u32 = 0xf4f7fa;
pub const LIT: u32 = 0xcfdae4;
pub const LIT_END: u32 = 0xa9b9c8;
pub const ON_BLUE: u32 = 0x12161a;

/// Corners: cards and dialogs, menus, and the items in them. Buttons, fields
/// and switches are fully round.
pub const CARD: f32 = 14.;
pub const MENU: f32 = 12.;
pub const ITEM: f32 = 8.;

/// Where the light goes: down, and a little to the right.
pub const LIGHT: f32 = 155.;

/// `from` towards the light, `to` away from it.
pub fn steel(from: u32, to: u32) -> gpui::Background {
    gpui::linear_gradient(LIGHT, gpui::linear_color_stop(c(from), 0.), gpui::linear_color_stop(c(to), 1.))
}

/// Lit steel: on, chosen, or the main button.
pub fn lit_steel() -> gpui::Background {
    steel(LIT_START, LIT_END)
}

/// The page: light from above that fades out quickly.
pub fn page() -> gpui::Background {
    gpui::linear_gradient(180., gpui::linear_color_stop(c(PAGE_LIGHT), 0.), gpui::linear_color_stop(c(WINDOW), 0.56))
}

/// The page's colour at `y` of `height`, for what has to cover a part of it.
pub fn page_at(y: f32, height: f32) -> u32 {
    let t = (y / (height * 0.56).max(1.)).clamp(0., 1.);
    let mix = |shift: u32| {
        let (a, b) = ((PAGE_LIGHT >> shift & 0xff) as f32, (WINDOW >> shift & 0xff) as f32);
        ((a + (b - a) * t).round() as u32) << shift
    };
    mix(16) | mix(8) | mix(0)
}

/// The DFU buttons' colours, the same in the drawing and the steps: Power
/// (Top, Side) violet, Volume Up brass, Home and Volume Down blue. On the Apple
/// TV Play/Pause and the power cord take Power's violet, Menu and the cable
/// the blue.
pub const BUTTON_POWER: u32 = 0xb5abd1;
pub const BUTTON_VOLUME_UP: u32 = 0xd2b06c;
pub const BUTTON_OTHER: u32 = BLUE;

/// The colour of a button named in the steps.
pub fn button_color(name: &str) -> u32 {
    match name {
        // The Fire TV Stick's GND point, as Power's (5.23).
        "Power" | "Play/Pause" | "power cord" | "GND" => BUTTON_POWER,
        "Volume Up" => BUTTON_VOLUME_UP,
        _ => BUTTON_OTHER,
    }
}
