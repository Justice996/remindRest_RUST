use eframe::egui::{Context, FontData, FontDefinitions, FontFamily, FontTweak};
use miniz_oxide::inflate::decompress_to_vec_zlib;

fn bundled_fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    // 与 epaint 0.29 的字体顺序和表情缩放保持一致。仅在启动时解压一次。
    let faces: [(&str, &[u8], f32); 4] = [
        (
            "Hack",
            include_bytes!(concat!(env!("OUT_DIR"), "/hack.z")),
            1.0,
        ),
        (
            "Ubuntu-Light",
            include_bytes!(concat!(env!("OUT_DIR"), "/ubuntu.z")),
            1.0,
        ),
        (
            "NotoEmoji-Regular",
            include_bytes!(concat!(env!("OUT_DIR"), "/noto.z")),
            0.81,
        ),
        (
            "emoji-icon-font",
            include_bytes!(concat!(env!("OUT_DIR"), "/icons.z")),
            0.90,
        ),
    ];
    for (name, compressed, scale) in faces {
        let bytes = decompress_to_vec_zlib(compressed).expect("内嵌字体损坏");
        let font = FontData::from_owned(bytes).tweak(FontTweak {
            scale,
            ..Default::default()
        });
        fonts.font_data.insert(name.into(), font);
        fonts
            .families
            .entry(FontFamily::Monospace)
            .or_default()
            .push(name.into());
        if name != "Hack" {
            fonts
                .families
                .entry(FontFamily::Proportional)
                .or_default()
                .push(name.into());
        }
    }
    fonts
}

pub fn setup_fonts(ctx: &Context) {
    let mut fonts = bundled_fonts();
    let windows = std::env::var_os("WINDIR").unwrap_or_else(|| r"C:\Windows".into());
    let path = std::path::PathBuf::from(windows)
        .join("Fonts")
        .join("msyh.ttc");
    if let Ok(data) = std::fs::read(path) {
        fonts
            .font_data
            .insert("system_ui".into(), FontData::from_owned(data));
        fonts
            .families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "system_ui".into());
        fonts
            .families
            .get_mut(&FontFamily::Monospace)
            .unwrap()
            .push("system_ui".into());
    }
    ctx.set_fonts(fonts);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compressed_fonts_match_egui_including_emoji_scale_and_fallback_order() {
        let loaded = bundled_fonts();
        let original = FontDefinitions::default();
        assert_eq!(loaded.families, original.families);
        assert_eq!(loaded.font_data.len(), original.font_data.len());
        for (name, expected) in original.font_data {
            assert!(loaded.font_data[&name] == expected, "字体不一致 {name}");
        }
    }
}
