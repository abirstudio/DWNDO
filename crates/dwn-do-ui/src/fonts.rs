//! Geist Mono (SIL OFL 1.1), the one face the shell uses for every string.

use std::sync::Arc;

use egui::{FontData, FontDefinitions, FontFamily, FontId, TextStyle};

pub const REGULAR: &[u8] = include_bytes!("../assets/fonts/GeistMono-Regular.ttf");
pub const MEDIUM: &[u8] = include_bytes!("../assets/fonts/GeistMono-Medium.ttf");
pub const SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/GeistMono-SemiBold.ttf");
pub const BOLD: &[u8] = include_bytes!("../assets/fonts/GeistMono-Bold.ttf");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Weight {
    Regular,
    Medium,
    SemiBold,
    Bold,
}

impl Weight {
    fn family(self) -> &'static str {
        match self {
            Weight::Regular => "gm",
            Weight::Medium => "gm-medium",
            Weight::SemiBold => "gm-semibold",
            Weight::Bold => "gm-bold",
        }
    }
}

/// A Geist Mono font at `size` logical px and the given static weight.
pub fn font(size: f32, weight: Weight) -> FontId {
    FontId::new(size, FontFamily::Name(weight.family().into()))
}

pub fn install(ctx: &egui::Context) {
    let mut defs = FontDefinitions::default();
    let fallbacks = defs
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();

    let faces: [(&str, Weight, &[u8]); 4] = [
        ("gm", Weight::Regular, REGULAR),
        ("gm-medium", Weight::Medium, MEDIUM),
        ("gm-semibold", Weight::SemiBold, SEMIBOLD),
        ("gm-bold", Weight::Bold, BOLD),
    ];
    for (key, _, bytes) in faces {
        defs.font_data
            .insert(key.to_owned(), Arc::new(FontData::from_static(bytes)));
        // The weight face first, then the default set so no glyph turns into tofu.
        let mut chain = vec![key.to_owned()];
        chain.extend(fallbacks.iter().cloned());
        defs.families.insert(FontFamily::Name(key.into()), chain);
    }
    for fam in [FontFamily::Proportional, FontFamily::Monospace] {
        if let Some(chain) = defs.families.get_mut(&fam) {
            chain.insert(0, "gm".to_owned());
        }
    }
    ctx.set_fonts(defs);

    ctx.all_styles_mut(|style| {
        style
            .text_styles
            .insert(TextStyle::Body, font(12.0, Weight::Regular));
        style
            .text_styles
            .insert(TextStyle::Button, font(12.0, Weight::SemiBold));
        style
            .text_styles
            .insert(TextStyle::Small, font(10.5, Weight::Regular));
        style
            .text_styles
            .insert(TextStyle::Heading, font(20.0, Weight::SemiBold));
        style
            .text_styles
            .insert(TextStyle::Monospace, font(16.0, Weight::Regular));
    });
}
