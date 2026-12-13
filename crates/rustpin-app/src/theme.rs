use std::sync::{LazyLock, RwLock};

use rustpin_core::Rgba;

pub const DEFAULT_THEME_KEY: &str = "solarized_light";
pub const DEFAULT_ACCENT_HEX: &str = "#268BD2";

pub const PURE_WHITE: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 0xFF);
pub const CONTRAST_OUTLINE: Rgba = Rgba::new(0x00, 0x00, 0x00, 0x8C);

pub const GLASS_BG: Rgba = Rgba::new(0x18, 0x1A, 0x20, 0xE8);
pub const GLASS_BORDER: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 0x26);
pub const GLASS_DIVIDER: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 0x16);

pub const TEXT_PRIMARY: Rgba = Rgba::new(0xF8, 0xFA, 0xFC, 0xFF);
pub const TEXT_SECONDARY: Rgba = Rgba::new(0xC6, 0xCC, 0xD8, 0xFF);

pub const FONT_UI_FAMILY: &str = "Microsoft YaHei UI";
pub const FONT_MONO_FAMILY: &str = "Consolas";

pub const FONT_SIZE_UI_TITLE: f32 = 20.5;
pub const FONT_SIZE_UI_BODY: f32 = 14.0;
pub const FONT_SIZE_UI_REGULAR: f32 = 13.0;
pub const FONT_SIZE_UI_SEMIBOLD: f32 = 13.0;
pub const FONT_SIZE_UI_VALUE: f32 = 15.0;
pub const FONT_SIZE_UI_CAPTION: f32 = 11.5;
pub const FONT_SIZE_MONO_SEMIBOLD: f32 = 13.0;
pub const FONT_SIZE_MONO_REGULAR: f32 = 12.0;

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    SolarizedLight,
    OfficeLight,
    SlateLight,
}

impl ThemePreset {
    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "office_light" => Self::OfficeLight,
            "slate_light" => Self::SlateLight,
            _ => Self::SolarizedLight,
        }
    }
}

pub const THEME_OPTIONS: [(&str, &str); 3] = [
    ("solarized_light", "Solarized 暖纸（极客护眼·默认）"),
    ("office_light", "办公净白（Classic Light）"),
    ("slate_light", "冷灰石墨（Slate Paper）"),
];

pub const ACCENT_PRESETS: [(&str, &str); 8] = [
    ("#268BD2", "Solarized 海蓝"),
    ("#2563EB", "商务钴蓝"),
    ("#2AA198", "青碧松石"),
    ("#6C71C4", "极客暮紫"),
    ("#0F766E", "墨玉翠青"),
    ("#B58900", "琥珀鎏金"),
    ("#CB4B16", "赤陶砖橙"),
    ("#334155", "石墨炭青"),
];

/// 全局统一动态配色令牌（支持 Solarized Light / 办公净白 / 冷灰石墨 底色与任意强调色切换）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeTokens {
    pub preset: ThemePreset,
    /// 主卡片、弹窗、输入框、侧边栏背景（Solarized `#FDF6E3` / Office `#FFFFFF`）
    pub surface: Rgba,
    /// 面板外层画布与分组底色（Solarized `#EEE8D5` / Office `#F5F6F8`）
    pub canvas_bg: Rgba,
    /// 卡片内行分隔细线
    pub divider: Rgba,
    /// 卡片与工具栏外框细边
    pub border: Rgba,
    /// 按钮/输入框/复选框描边
    pub control_border: Rgba,
    /// 悬浮工具栏半透明背景
    pub toolbar_bg: Rgba,
    /// 控件悬停浅底色
    pub toolbar_hover: Rgba,
    /// 主题强调色淡底（按钮激活、列表选中、标签胶囊）
    pub toolbar_active: Rgba,
    /// 悬浮条左侧 6 点抓手
    pub toolbar_grip: Rgba,
    /// 主文字与图标前景色
    pub toolbar_icon: Rgba,
    /// 禁用态文字与图标色
    pub toolbar_icon_disabled: Rgba,
    /// Tooltip 快捷键胶囊底色
    pub tooltip_key_bg: Rgba,
    /// 次级正文颜色
    pub text_muted: Rgba,
    /// 辅助提示、注释文字颜色
    pub text_hint: Rgba,
    /// 用户自选主题强调色
    pub accent: Rgba,
    /// 强调色悬停态
    pub accent_hover: Rgba,
    /// 强调色半透明高亮（辅助线、滑块激活光环）
    pub accent_soft: Rgba,
    /// 卡片悬停高亮边框
    pub card_hover_border: Rgba,
    /// 强调色填充按钮上的高对比文字/对勾色
    pub on_accent: Rgba,
    pub danger: Rgba,
    pub danger_soft: Rgba,
    pub danger_btn_bg: Rgba,
    pub danger_btn_hover: Rgba,
    pub success_green: Rgba,
    pub success_soft: Rgba,
    pub success_text: Rgba,
    /// 贴图卡片边框与外发光色（跟随主题强调色）
    pub pin_border: Rgba,
    pub pin_border_hover: Rgba,
    pub pin_glow: Rgba,
    pub pin_glow_hover: Rgba,
}

impl ThemeTokens {
    pub fn build(preset: ThemePreset, accent: Rgba) -> Self {
        let accent = Rgba::new(accent.r, accent.g, accent.b, 0xFF);
        let (
            surface,
            canvas_bg,
            divider,
            border,
            control_border,
            toolbar_bg,
            toolbar_hover,
            toolbar_grip,
            toolbar_icon,
            toolbar_icon_disabled,
            tooltip_key_bg,
            text_muted,
            text_hint,
            danger,
            danger_soft,
            danger_btn_bg,
            danger_btn_hover,
            success_green,
            success_soft,
            success_text,
        ) = match preset {
            ThemePreset::SolarizedLight => (
                Rgba::new(0xFD, 0xF6, 0xE3, 0xFF),
                Rgba::new(0xEE, 0xE8, 0xD5, 0xFF),
                Rgba::new(0xE4, 0xDC, 0xC4, 0xFF),
                Rgba::new(0xD8, 0xCE, 0xB4, 0xFF),
                Rgba::new(0xC7, 0xBD, 0xA2, 0xFF),
                Rgba::new(0xFD, 0xF6, 0xE3, 0xFA),
                Rgba::new(0xEA, 0xE2, 0xCC, 0xFF),
                Rgba::new(0xB8, 0xAE, 0x94, 0xFF),
                Rgba::new(0x3B, 0x4D, 0x54, 0xFF),
                Rgba::new(0xAD, 0xA4, 0x8C, 0xFF),
                Rgba::new(0xE4, 0xDC, 0xC4, 0xFF),
                Rgba::new(0x58, 0x6E, 0x75, 0xFF),
                Rgba::new(0x7C, 0x8E, 0x92, 0xFF),
                Rgba::new(0xDC, 0x32, 0x2F, 0xFF),
                Rgba::new(0xFC, 0xE4, 0xDF, 0xFF),
                Rgba::new(0xCB, 0x38, 0x34, 0xFF),
                Rgba::new(0xB2, 0x2A, 0x27, 0xFF),
                Rgba::new(0x2E, 0x9E, 0x5B, 0xFF),
                Rgba::new(0xE2, 0xF0, 0xDF, 0xFF),
                Rgba::new(0x24, 0x78, 0x49, 0xFF),
            ),
            ThemePreset::OfficeLight => (
                Rgba::new(0xFF, 0xFF, 0xFF, 0xFF),
                Rgba::new(0xF5, 0xF6, 0xF8, 0xFF),
                Rgba::new(0xEE, 0xF0, 0xF4, 0xFF),
                Rgba::new(0xE2, 0xE6, 0xED, 0xFF),
                Rgba::new(0xD8, 0xDE, 0xE8, 0xFF),
                Rgba::new(0xFF, 0xFF, 0xFF, 0xFA),
                Rgba::new(0xEE, 0xF1, 0xF6, 0xFF),
                Rgba::new(0xC2, 0xC8, 0xD4, 0xFF),
                Rgba::new(0x1F, 0x23, 0x29, 0xFF),
                Rgba::new(0xC5, 0xCB, 0xD6, 0xFF),
                Rgba::new(0xE2, 0xE4, 0xE9, 0xFF),
                Rgba::new(0x52, 0x5B, 0x6A, 0xFF),
                Rgba::new(0x78, 0x82, 0x94, 0xFF),
                Rgba::new(0xDC, 0x38, 0x38, 0xFF),
                Rgba::new(0xFF, 0xEC, 0xEC, 0xFF),
                Rgba::new(0xDC, 0x38, 0x38, 0xFF),
                Rgba::new(0xC4, 0x2B, 0x2B, 0xFF),
                Rgba::new(0x24, 0xA8, 0x6B, 0xFF),
                Rgba::new(0xE6, 0xF4, 0xEC, 0xFF),
                Rgba::new(0x1F, 0x7F, 0x4E, 0xFF),
            ),
            ThemePreset::SlateLight => (
                Rgba::new(0xF8, 0xFA, 0xFC, 0xFF),
                Rgba::new(0xEA, 0xEF, 0xF5, 0xFF),
                Rgba::new(0xE0, 0xE7, 0xF0, 0xFF),
                Rgba::new(0xD3, 0xDC, 0xE8, 0xFF),
                Rgba::new(0xC2, 0xCD, 0xDC, 0xFF),
                Rgba::new(0xF8, 0xFA, 0xFC, 0xFA),
                Rgba::new(0xE5, 0xEC, 0xF4, 0xFF),
                Rgba::new(0xA8, 0xB5, 0xC8, 0xFF),
                Rgba::new(0x1E, 0x29, 0x3B, 0xFF),
                Rgba::new(0xB4, 0xC0, 0xD0, 0xFF),
                Rgba::new(0xDC, 0xE4, 0xEF, 0xFF),
                Rgba::new(0x47, 0x55, 0x69, 0xFF),
                Rgba::new(0x6B, 0x7C, 0x93, 0xFF),
                Rgba::new(0xDC, 0x38, 0x38, 0xFF),
                Rgba::new(0xFE, 0xE8, 0xE8, 0xFF),
                Rgba::new(0xDC, 0x38, 0x38, 0xFF),
                Rgba::new(0xC4, 0x2B, 0x2B, 0xFF),
                Rgba::new(0x24, 0xA8, 0x6B, 0xFF),
                Rgba::new(0xE3, 0xF5, 0xEC, 0xFF),
                Rgba::new(0x1A, 0x7F, 0x50, 0xFF),
            ),
        };

        let lum = relative_luminance(accent);
        let accent_hover = if lum < 0.14 {
            mix_rgb(accent, PURE_WHITE, 0.16)
        } else {
            mix_rgb(accent, Rgba::new(0x10, 0x16, 0x1E, 0xFF), 0.16)
        };
        let on_accent = if lum > 0.62 {
            Rgba::new(0x1F, 0x23, 0x29, 0xFF)
        } else {
            PURE_WHITE
        };
        let toolbar_active = mix_rgb(surface, accent, 0.14);
        let accent_soft = Rgba::new(accent.r, accent.g, accent.b, 0x66);
        let card_hover_border = mix_rgb(surface, accent, 0.45);
        let pin_border = mix_rgb(accent, PURE_WHITE, 0.08);
        let pin_border_hover = mix_rgb(accent, PURE_WHITE, 0.24);
        let pin_glow = accent;
        let pin_glow_hover = mix_rgb(accent, PURE_WHITE, 0.12);

        Self {
            preset,
            surface,
            canvas_bg,
            divider,
            border,
            control_border,
            toolbar_bg,
            toolbar_hover,
            toolbar_active,
            toolbar_grip,
            toolbar_icon,
            toolbar_icon_disabled,
            tooltip_key_bg,
            text_muted,
            text_hint,
            accent,
            accent_hover,
            accent_soft,
            card_hover_border,
            on_accent,
            danger,
            danger_soft,
            danger_btn_bg,
            danger_btn_hover,
            success_green,
            success_soft,
            success_text,
            pin_border,
            pin_border_hover,
            pin_glow,
            pin_glow_hover,
        }
    }

    #[inline]
    pub const fn surface_colorref(self) -> u32 {
        (self.surface.r as u32) | ((self.surface.g as u32) << 8) | ((self.surface.b as u32) << 16)
    }

    #[inline]
    pub const fn text_colorref(self) -> u32 {
        (self.toolbar_icon.r as u32)
            | ((self.toolbar_icon.g as u32) << 8)
            | ((self.toolbar_icon.b as u32) << 16)
    }
}

#[inline]
fn relative_luminance(c: Rgba) -> f32 {
    (0.2126 * c.r as f32 + 0.7152 * c.g as f32 + 0.0722 * c.b as f32) / 255.0
}

#[inline]
fn mix_rgb(a: Rgba, b: Rgba, t: f32) -> Rgba {
    let t = t.clamp(0.0, 1.0);
    let inv = 1.0 - t;
    Rgba::new(
        (a.r as f32 * inv + b.r as f32 * t)
            .round()
            .clamp(0.0, 255.0) as u8,
        (a.g as f32 * inv + b.g as f32 * t)
            .round()
            .clamp(0.0, 255.0) as u8,
        (a.b as f32 * inv + b.b as f32 * t)
            .round()
            .clamp(0.0, 255.0) as u8,
        0xFF,
    )
}

pub fn parse_accent_hex(raw: &str) -> Option<Rgba> {
    let s = raw.trim();
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some(Rgba::new(r, g, b, 0xFF))
}

pub fn normalize_accent_hex(raw: &str) -> Option<String> {
    let c = parse_accent_hex(raw)?;
    Some(format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b))
}

static ACTIVE_THEME: LazyLock<RwLock<ThemeTokens>> = LazyLock::new(|| {
    let default_accent =
        parse_accent_hex(DEFAULT_ACCENT_HEX).unwrap_or(Rgba::new(0x26, 0x8B, 0xD2, 0xFF));
    RwLock::new(ThemeTokens::build(
        ThemePreset::SolarizedLight,
        default_accent,
    ))
});

#[inline]
pub fn current() -> ThemeTokens {
    *ACTIVE_THEME
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn apply_theme(theme_key: &str, accent_hex: &str) -> ThemeTokens {
    let preset = ThemePreset::from_key(theme_key);
    let accent = parse_accent_hex(accent_hex)
        .or_else(|| parse_accent_hex(DEFAULT_ACCENT_HEX))
        .unwrap_or(Rgba::new(0x26, 0x8B, 0xD2, 0xFF));
    let tokens = ThemeTokens::build(preset, accent);
    let mut guard = ACTIVE_THEME
        .write()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    *guard = tokens;
    tokens
}

/// 所有工具栏（主截图 / 长截图 / 录屏）共享的布局、圆角、线宽与图标缩放规范。
/// 后续调整工具栏外观风格，只需修改此配置即可全局同步生效。
#[derive(Debug, Clone, Copy)]
pub struct ToolbarTheme {
    pub scale: f32,
    pub pad_x: i32,
    pub pad_y: i32,
    pub grip_w: i32,
    pub btn_size: i32,
    pub gap: i32,
    pub divider_w: i32,
    pub bar_h: i32,
    pub margin: i32,
    pub bar_radius: f32,
    pub btn_radius: f32,
    pub border_width: f32,
    /// 与主工具栏完全一致的图标绘制倍率（1.24x）
    pub icon_scale: f32,
    pub tooltip_h: i32,
    pub tooltip_radius: f32,
    pub tooltip_gap: i32,
    pub tooltip_pad_x: i32,
    pub tooltip_key_h: i32,
    pub tooltip_key_radius: f32,
    pub popover_radius: f32,
    pub popover_pad: i32,
    pub popover_title_h: i32,
    pub popover_row_h: i32,
    pub popover_row_gap: i32,
    pub popover_arrow_h: f32,
    pub popover_arrow_half_w: f32,
    pub popover_shadow_pad: i32,
    pub popover_gap: i32,
}

impl ToolbarTheme {
    pub fn for_scale(scale: f32) -> Self {
        let s = scale.clamp(1.0, 3.0);
        let pad_x = (10.0 * s).round() as i32;
        let pad_y = (6.0 * s).round() as i32;
        let grip_w = (18.0 * s).round() as i32;
        let btn_size = (38.0 * s).round() as i32;
        let gap = (4.0 * s).round() as i32;
        let divider_w = (12.0 * s).round() as i32;
        Self {
            scale: s,
            pad_x,
            pad_y,
            grip_w,
            btn_size,
            gap,
            divider_w,
            bar_h: pad_y * 2 + btn_size,
            margin: (10.0 * s).round() as i32,
            bar_radius: 10.0 * s,
            btn_radius: 6.0 * s,
            border_width: 1.0,
            icon_scale: s * 1.24,
            tooltip_h: (30.0 * s).round() as i32,
            tooltip_radius: 9.0 * s,
            tooltip_gap: (8.0 * s).round() as i32,
            tooltip_pad_x: (10.0 * s).round() as i32,
            tooltip_key_h: (20.0 * s).round() as i32,
            tooltip_key_radius: 5.0 * s,
            popover_radius: 10.0 * s,
            popover_pad: (7.0 * s).round() as i32,
            popover_title_h: (26.0 * s).round() as i32,
            popover_row_h: (32.0 * s).round() as i32,
            popover_row_gap: (2.0 * s).round() as i32,
            popover_arrow_h: 6.5 * s,
            popover_arrow_half_w: 6.5 * s,
            popover_shadow_pad: (11.0 * s).round() as i32,
            popover_gap: (4.0 * s).round() as i32,
        }
    }
}

/// 设置中心、截图历史等独立面板窗口共享的布局与圆角规范（与主工具栏共享全局色板）。
#[derive(Debug, Clone, Copy)]
pub struct PanelTheme {
    pub scale: f32,
    pub sidebar_w: i32,
    pub content_pad: i32,
    pub card_radius: f32,
    pub card_pad_x: i32,
    pub card_pad_y: i32,
    pub row_h: i32,
    pub ctrl_radius: f32,
    pub btn_h: i32,
    pub dropdown_w: i32,
    pub dropdown_h: i32,
    pub checkbox_sz: i32,
}

impl PanelTheme {
    pub fn for_scale(scale: f32) -> Self {
        let s = scale.clamp(1.0, 3.0);
        Self {
            scale: s,
            sidebar_w: (206.0 * s).round() as i32,
            content_pad: (26.0 * s).round() as i32,
            card_radius: 12.0 * s,
            card_pad_x: (22.0 * s).round() as i32,
            card_pad_y: (14.0 * s).round() as i32,
            row_h: (54.0 * s).round() as i32,
            ctrl_radius: 7.0 * s,
            btn_h: (36.0 * s).round() as i32,
            dropdown_w: (236.0 * s).round() as i32,
            dropdown_h: (36.0 * s).round() as i32,
            checkbox_sz: (18.0 * s).round() as i32,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn solarized_light_tokens_have_warm_paper_and_readable_contrast() {
        let default_accent = parse_accent_hex(DEFAULT_ACCENT_HEX).unwrap();
        let t = ThemeTokens::build(ThemePreset::SolarizedLight, default_accent);
        assert_eq!(t.surface, Rgba::new(0xFD, 0xF6, 0xE3, 0xFF));
        assert_eq!(t.canvas_bg, Rgba::new(0xEE, 0xE8, 0xD5, 0xFF));
        assert_eq!(t.accent, Rgba::new(0x26, 0x8B, 0xD2, 0xFF));
        assert_eq!(t.on_accent, PURE_WHITE);
    }

    #[test]
    fn bright_custom_accent_uses_dark_on_accent_text() {
        let light = parse_accent_hex("#F2C94C").unwrap();
        let t = ThemeTokens::build(ThemePreset::OfficeLight, light);
        assert_eq!(t.on_accent, Rgba::new(0x1F, 0x23, 0x29, 0xFF));
    }

    #[test]
    fn accent_hex_normalization_accepts_with_or_without_hash() {
        assert_eq!(normalize_accent_hex(" 268bd2 ").as_deref(), Some("#268BD2"));
        assert_eq!(normalize_accent_hex("#6c71c4").as_deref(), Some("#6C71C4"));
        assert!(normalize_accent_hex("#GGGGGG").is_none());
        assert!(normalize_accent_hex("#12345").is_none());
    }
}
