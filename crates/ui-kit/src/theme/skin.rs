//! The SolidCraft skin (#655, `docs/decisions/655-solidcraft-full-look.md`):
//! the built-in `Tokens::DARK` and `Tokens::LIGHT` are SolidCraft's own
//! dark and light palettes (`solidcraft_theme::Tokens`), mapped onto this
//! table's names at compile time. One place maps the chrome: grounds, text,
//! hairlines, accent, field fills, selection, the viewport ground and the
//! widget corner radius. The CAM-only groups (viewport furniture, overlays, tool
//! drawings with their refusal and warning inks, mount marks, the window
//! close button) and the
//! dense geometry (row and control heights, ribbon metrics, spacing) stay
//! CamCraft's own, from the classic table of the same ground.
//! Provenance: our own mapping over SolidCraft's public token contract
//! (`crates/theme`, used with the maintainers' permission, LICENSE-BRAND
//! 3a, recorded in decision 655); no HSMWorks material.

use egui::Color32;
use solidcraft_theme::Tokens as Sc;

use super::Tokens;

/// The warning ink on a light ground (#655, sn3ro's pre-check on #4245):
/// SolidCraft's light `surface_ink`, the orange family of egui's warning,
/// 5.4:1 on the light panel (egui's orange read 2.2:1 there).
pub const LIGHT_WARN: Color32 = Sc::light().surface_ink;

/// The refusal (error) ink on a light ground (#655): SolidCraft's light
/// `form_error`, 6.6:1 on the light panel (the house `#FF5959` read 3.0:1).
pub const LIGHT_ERROR: Color32 = Sc::light().form_error;

/// The missing-reference ink on a light ground (#655): SolidCraft's light
/// `icon` grey, 8.1:1 on the light panel (the house `#B8B8C8` read 1.9:1).
/// The chip label is text, so it takes the body tier.
pub const LIGHT_MISSING: Color32 = Sc::light().icon;

/// The light theme's warning and refusal inks in egui's slots (#655):
/// both are body text; a dark ground keeps egui's own.
pub fn light_text_inks(v: &mut egui::Visuals, ink: Color32) {
    if crate::contrast::light_ground(ink) {
        v.warn_fg_color = LIGHT_WARN;
        v.error_fg_color = LIGHT_ERROR;
    }
}

/// `a` moved toward `b` by `num`/256 per channel, at compile time.
const fn mix(a: Color32, b: Color32, num: u16) -> Color32 {
    const fn ch(x: u8, y: u8, n: u16) -> u8 {
        let (x, y) = (x as u16, y as u16);
        let v = if y >= x { x + (y - x) * n / 256 } else { x - (x - y) * n / 256 };
        v as u8
    }
    Color32::from_rgb(ch(a.r(), b.r(), num), ch(a.g(), b.g(), num), ch(a.b(), b.b(), num))
}

/// Map SolidCraft palette `sc` onto CamCraft's token names. `base` is the
/// classic table of the same ground: it gives every CAM-only colour and
/// all geometry except the corner radii.
#[must_use]
pub const fn from_solidcraft(sc: &Sc, base: Tokens, dark: bool) -> Tokens {
    let mut t = base;
    t.ink = sc.panel;
    t.ink_alt = sc.panel_header;
    t.well = sc.field;
    t.text = sc.text;
    t.text_dim = sc.text_dim;
    // SolidCraft has no third text step: the faint ink sits between the
    // dim ink and the panel, for disabled painted text only.
    t.text_faint = mix(sc.text_dim, sc.panel, 80);
    t.border = sc.border;
    t.accent = sc.accent;
    t.accent_hover = if dark { mix(sc.accent, Color32::WHITE, 48) } else { mix(sc.accent, Color32::BLACK, 40) };
    t.field_bg = sc.control_fill;
    t.field_hover = sc.hover;
    t.field_active = sc.accent_soft;
    t.selection_bg = sc.accent_soft;
    t.selection_stroke = sc.accent;
    t.viewport = sc.viewport_top;
    t.ribbon_ink = sc.icon;
    // SolidCraft's horizontal egui spacing (its `apply`) and its type sizes
    // for the painted rows and captions. Control and row heights stay
    // egui's 18 / CamCraft's 20, which SolidCraft's own egui widgets use too
    // (its kit form rows bring their own 28-point height).
    // Vertical spacing stays CamCraft's (3 / 1): with SolidCraft's 4 / 3 the
    // property pages no longer fit at 1280x720 (decision 655).
    t.item_spacing_x = sc.space_6;
    t.button_padding_x = sc.space_6;
    t.font_row = sc.font_label;
    t.font_row_suffix = sc.font_small;
    t.font_label = sc.font_small;
    t.font_label_min = sc.font_micro;
    t.font_caption = sc.font_panel;
    t.font_op_tab = sc.font_body;
    t.radius_widget = sc.radius_sm / 2;
    t
}

impl Tokens {
    /// The built-in dark theme: SolidCraft's dark palette.
    pub const DARK: Tokens = from_solidcraft(&Sc::dark(), Tokens::CLASSIC_DARK, true);
    /// The built-in light theme: SolidCraft's light palette.
    pub const LIGHT: Tokens = from_solidcraft(&Sc::light(), Tokens::CLASSIC_LIGHT, false);

    /// True for the two built-in (SolidCraft) tables: SolidCraft's own
    /// kit controls then draw with its palette as it is, without an
    /// accent of a theme file.
    #[must_use]
    pub fn is_built_in(&self) -> bool {
        *self == Tokens::DARK || *self == Tokens::LIGHT
    }
}

/// The ink of text on an accent fill (a primary button, a selected tab):
/// SolidCraft's `on_accent` (white) on the built-in tables - a bold label,
/// 3:1 tier (3.54:1 dark, 4.39:1 light); a theme file gets the better of
/// white and black on its own accent (`contrast::on_fill`), which a pale
/// accent needs.
#[must_use]
pub fn on_accent(t: &Tokens) -> Color32 {
    if t.is_built_in() {
        let sc = if crate::contrast::light_ground(t.ink) { Sc::light() } else { Sc::dark() };
        sc.on_accent
    } else {
        crate::contrast::on_fill(t.accent)
    }
}

/// Publish the theme to SolidCraft's kit (its per-thread state): dark or
/// light from the ground, and a theme file's accent over SolidCraft's own.
/// The kit controls CamCraft draws then match the table on screen.
pub fn publish(t: &Tokens) {
    let dark = !crate::contrast::light_ground(t.ink);
    solidcraft_theme::set_dark(dark);
    solidcraft_theme::set_accent(if t.is_built_in() { None } else { Some(t.accent) });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_tables_are_solidcraft_palettes() {
        for (t, sc) in [(Tokens::DARK, Sc::dark()), (Tokens::LIGHT, Sc::light())] {
            assert_eq!(t.ink, sc.panel);
            assert_eq!(t.ink_alt, sc.panel_header);
            assert_eq!(t.text, sc.text);
            assert_eq!(t.border, sc.border);
            assert_eq!(t.accent, sc.accent);
            assert_eq!(t.field_bg, sc.control_fill);
            assert_eq!(t.selection_bg, sc.accent_soft);
        }
    }

    #[test]
    fn the_cam_groups_and_the_dense_geometry_stay_camcraft_s() {
        for (t, c) in [(Tokens::DARK, Tokens::CLASSIC_DARK), (Tokens::LIGHT, Tokens::CLASSIC_LIGHT)] {
            assert_eq!(t.tool_ground, c.tool_ground);
            assert_eq!(t.cube_label, c.cube_label);
            assert_eq!(t.overlay_panel, c.overlay_panel);
            assert_eq!(t.control_height, c.control_height);
            assert_eq!(t.row_height, c.row_height);
            assert_eq!(t.cell_h, c.cell_h);
        }
    }

    #[test]
    fn text_on_the_accent_clears_the_bold_label_floor() {
        // A button's label on its fill is a bold label: the 3:1 tier.
        for t in [Tokens::DARK, Tokens::LIGHT] {
            let r = crate::contrast::ratio(on_accent(&t), t.accent);
            assert!(r >= crate::contrast::DIM, "text on the accent reads {r:.2}:1");
        }
    }

    #[test]
    fn publish_follows_the_ground() {
        publish(&Tokens::LIGHT);
        assert!(!solidcraft_theme::is_dark());
        assert_eq!(solidcraft_theme::accent(), None);
        let mut file = Tokens::DARK;
        file.accent = Color32::from_rgb(200, 90, 40);
        publish(&file);
        assert!(solidcraft_theme::is_dark());
        assert_eq!(solidcraft_theme::accent(), Some(file.accent));
    }
}
