//! Design tokens from the DWNDO v2 design doc, section 9.1.

use egui::Color32;

use crate::model::Kind;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Dark,
    Light,
}

#[derive(Clone, Copy, Debug)]
pub struct Palette {
    pub mode: Mode,
    pub window: Color32,
    pub sidebar: Color32,
    pub content: Color32,
    pub surface: Color32,
    pub surface_hover: Color32,
    pub border: Color32,
    pub text: Color32,
    pub text_muted: Color32,
    pub accent: Color32,
    pub accent_ink: Color32,
    pub accent_soft: Color32,
    pub control: Color32,
    pub control_ink: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub focus: Color32,
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Palette {
    pub fn dark() -> Self {
        Self {
            mode: Mode::Dark,
            window: rgb(0x191A1D),
            sidebar: rgb(0x141518),
            content: rgb(0x1D1E22),
            surface: rgb(0x24252A),
            surface_hover: rgb(0x2A2B31),
            border: rgb(0x2D2E34),
            text: rgb(0xECECF0),
            // A touch lighter than #94959E so muted meta text still clears AA on the
            // accent-soft selected row (4.7:1 instead of 4.45:1).
            text_muted: rgb(0x9899A2),
            accent: rgb(0x3EC7B0),
            accent_ink: rgb(0x0F2420),
            accent_soft: Color32::from_rgba_unmultiplied(62, 199, 176, 31),
            control: rgb(0xECECF0),
            control_ink: rgb(0x17181B),
            success: rgb(0x4ECB71),
            warning: rgb(0xF0B45A),
            danger: rgb(0xF1707B),
            focus: rgb(0x3EC7B0),
        }
    }

    pub fn light() -> Self {
        Self {
            mode: Mode::Light,
            window: rgb(0xF4F4F5),
            sidebar: rgb(0xEDEDF0),
            content: rgb(0xFAFAFB),
            surface: rgb(0xFFFFFF),
            surface_hover: rgb(0xF1F1F4),
            border: rgb(0xE2E2E7),
            text: rgb(0x1B1C20),
            // Darker than the first mockup so small muted text still passes AA on the
            // sidebar (#EDEDF0): 4.8:1 instead of 4.2:1.
            text_muted: rgb(0x66676F),
            // 5.4:1 on content and 4.8:1 on the sidebar, so badges and link-like text pass.
            accent: rgb(0x0C7569),
            accent_ink: rgb(0xFFFFFF),
            accent_soft: rgb(0xE2F3F0),
            control: rgb(0x1B1C20),
            control_ink: rgb(0xFFFFFF),
            success: rgb(0x0F7B53),
            warning: rgb(0x8A5A00),
            danger: rgb(0xB4232F),
            focus: rgb(0x0C7569),
        }
    }

    pub fn of(mode: Mode) -> Self {
        match mode {
            Mode::Dark => Self::dark(),
            Mode::Light => Self::light(),
        }
    }

    pub fn is_dark(&self) -> bool {
        self.mode == Mode::Dark
    }

    /// Title bar and sidebar fill: translucent over Mica, solid without it.
    pub fn glass_fill(&self, glass: bool) -> Color32 {
        if glass {
            Color32::from_rgba_unmultiplied(
                self.sidebar.r(),
                self.sidebar.g(),
                self.sidebar.b(),
                200,
            )
        } else {
            self.sidebar
        }
    }

    /// Tinted chip background and readable type colour for a file type. The light theme's
    /// chip inks are darker than the semantic status tokens so 9.5 px caps clear AA on
    /// their own 16% tint (4.7-4.8:1), while the chips still read as amber, teal and green.
    pub fn kind_colors(&self, kind: Kind) -> (Color32, Color32) {
        let (color, alpha) = if self.is_dark() {
            match kind {
                Kind::Iso => (self.warning, 0.16),
                Kind::Zip => (self.accent, 0.16),
                Kind::Exe => (self.success, 0.16),
                Kind::Other => (self.text_muted, 0.16),
            }
        } else {
            let ink = match kind {
                Kind::Iso => rgb(0x7F5200),
                Kind::Zip => rgb(0x0A6B60),
                Kind::Exe => rgb(0x0C6E49),
                Kind::Other => rgb(0x4A4A4A),
            };
            (ink, 0.16)
        };
        (with_alpha(color, alpha), color)
    }
}

/// `color` at `t` of its alpha (0..=1).
pub fn with_alpha(color: Color32, t: f32) -> Color32 {
    let a = (color.a() as f32 * t.clamp(0.0, 1.0)).round() as u8;
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), a)
}

/// The egui visuals for the one native widget the shell embeds: the search field.
pub fn apply_visuals(ctx: &egui::Context, p: &Palette) {
    let mut v = if p.is_dark() {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.override_text_color = Some(p.text);
    v.extreme_bg_color = p.surface;
    v.faint_bg_color = p.surface_hover;
    v.panel_fill = Color32::TRANSPARENT;
    v.window_fill = p.surface;
    v.window_stroke = egui::Stroke::new(1.0, p.border);
    v.selection.bg_fill = with_alpha(p.accent, 0.35);
    v.selection.stroke = egui::Stroke::new(1.0, p.accent);
    v.text_cursor.stroke = egui::Stroke::new(1.5, p.accent);
    ctx.set_visuals(v);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linear(c: u8) -> f32 {
        let c = c as f32 / 255.0;
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    }

    fn contrast(a: Color32, b: Color32) -> f32 {
        let la = lum(a);
        let lb = lum(b);
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    fn lum(c: Color32) -> f32 {
        0.2126 * linear(c.r()) + 0.7152 * linear(c.g()) + 0.0722 * linear(c.b())
    }

    /// Composite a possibly translucent foreground colour over an opaque background.
    /// `Color32` channels are already premultiplied, so add `fg + bg * (1 - a)`.
    fn over(fg: Color32, bg: Color32) -> Color32 {
        let keep = 1.0 - fg.a() as f32 / 255.0;
        let mix = |f: u8, b: u8| (f as f32 + b as f32 * keep).round().clamp(0.0, 255.0) as u8;
        Color32::from_rgb(
            mix(fg.r(), bg.r()),
            mix(fg.g(), bg.g()),
            mix(fg.b(), bg.b()),
        )
    }

    #[test]
    fn palettes_meet_aa_text_contrast() {
        for p in [Palette::dark(), Palette::light()] {
            let selected = over(p.accent_soft, p.content);
            let pairs = [
                ("text / content", p.text, p.content),
                ("text_muted / content", p.text_muted, p.content),
                ("text_muted / sidebar", p.text_muted, p.sidebar),
                ("text_muted / selected row", p.text_muted, selected),
                ("accent / content", p.accent, p.content),
                ("accent / sidebar", p.accent, p.sidebar),
                ("accent / selected row", p.accent, selected),
                ("control ink / control", p.control_ink, p.control),
                ("danger / surface", p.danger, p.surface),
                ("success / content", p.success, p.content),
                ("warning / content", p.warning, p.content),
                ("focus ring / surface", p.focus, p.surface),
            ];
            for (name, fg, bg) in pairs {
                let ratio = contrast(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "{:?} {name}: {ratio:.2}:1 is below AA 4.5:1",
                    p.mode
                );
            }
            for kind in [Kind::Iso, Kind::Zip, Kind::Exe] {
                let (bg, fg) = p.kind_colors(kind);
                let bg = over(bg, p.content);
                let ratio = contrast(fg, bg);
                assert!(
                    ratio >= 4.5,
                    "{:?} {kind:?} chip: {ratio:.2}:1 is below AA 4.5:1",
                    p.mode
                );
            }
        }
    }
}
