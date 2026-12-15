use std::sync::{LazyLock, RwLock};

use rustpin_core::Rgba;

pub const DEFAULT_THEME_KEY: &str = "solarized_light";
pub const DEFAULT_ACCENT_HEX: &str = "#5C6B73";

pub const PURE_WHITE: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 0xFF);
pub const CONTRAST_OUTLINE: Rgba = Rgba::new(0x00, 0x00, 0x00, 0x8C);

pub const GLASS_BG: Rgba = Rgba::new(0x18, 0x1A, 0x20, 0xE8);
pub const GLASS_BORDER: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 0x26);
pub const GLASS_DIVIDER: Rgba = Rgba::new(0xFF, 0xFF, 0xFF, 0x16);

pub const TEXT_PRIMARY: Rgba = Rgba::new(0xF8, 0xFA, 0xFC, 0xFF);
pub const TEXT_SECONDARY: Rgba = Rgba::new(0xC6, 0xCC, 0xD8, 0xFF);

pub const FONT_UI_FAMILY: &str = "Microsoft YaHei UI";
pub const FONT_UI_VARIABLE_FAMILY: &str = "Segoe UI Variable Text";
pub const FONT_MONO_FAMILY: &str = "Consolas";

pub const FONT_SIZE_UI_TITLE: f32 = 18.5;
pub const FONT_SIZE_UI_BODY: f32 = 13.5;
pub const FONT_SIZE_UI_REGULAR: f32 = 13.0;
pub const FONT_SIZE_UI_SEMIBOLD: f32 = 13.5;
pub const FONT_SIZE_UI_VALUE: f32 = 14.5;
pub const FONT_SIZE_UI_CAPTION: f32 = 11.5;
pub const FONT_SIZE_MONO_SEMIBOLD: f32 = 12.5;
pub const FONT_SIZE_MONO_REGULAR: f32 = 12.0;

#[allow(clippy::enum_variant_names)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    SolarizedLight,
    OfficeLight,
}

impl ThemePreset {
    pub fn from_key(key: &str) -> Self {
        match key.trim().to_ascii_lowercase().as_str() {
            "office_light" => Self::OfficeLight,
            _ => Self::SolarizedLight,
        }
    }

    pub const fn default_accent_hex(self) -> &'static str {
        match self {
            Self::SolarizedLight => "#5C6B73",
            Self::OfficeLight => "#27272A",
        }
    }
}

pub const THEME_OPTIONS: [(&str, &str); 2] = [
    ("solarized_light", "Solarized 暖纸"),
    ("office_light", "办公净白"),
];

/// 可选纯色强调色圆点（无文字命名，克制低饱和工业色调）。
pub const ACCENT_PRESETS: [&str; 4] = ["#3F3F46", "#4A6572", "#4D6A58", "#8C5A4F"];

/// 全局统一动态配色令牌（极简双主题：Solarized 暖纸 / 办公净白）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThemeTokens {
    pub preset: ThemePreset,
    /// 主背景与卡片背景（Solarized `#FBF6EA` / 办公净白 `#FFFFFF`）
    pub surface: Rgba,
    /// 面板外层画布主背景（Solarized `#FBF6EA` / 办公净白 `#FFFFFF`）
    pub canvas_bg: Rgba,
    /// 顶部标题栏、配置栏及侧边导航栏底色（Solarized `#F3ECE0` / 办公净白 `#F7F7F8`）
    pub header_bg: Rgba,
    /// 输入框/按钮/徽章控件底色（Solarized `#F5EFE3` / 办公净白 `#F3F4F6`）
    pub control_bg: Rgba,
    /// 卡片内行分隔细线（1px）
    pub divider: Rgba,
    /// 卡片与工具栏 1px 细线边框（Solarized `#DFD6C5` / 办公净白 `#E5E7EB`）
    pub border: Rgba,
    /// 按钮/输入框/复选框描边（Solarized `#DFD6C5` / 办公净白 `#E5E7EB`）
    pub control_border: Rgba,
    /// 输入框/控件聚焦细线边框（Solarized `#B8AE9C` / 办公净白 `#9CA3AF`）
    pub focus_border: Rgba,
    /// 悬浮工具栏背景
    pub toolbar_bg: Rgba,
    /// 控件悬停底色（Solarized `#EAE2D3` / 办公净白 `#EAECEF`）
    pub toolbar_hover: Rgba,
    /// 主题强调色淡底（按钮激活、列表选中、标签胶囊）
    pub toolbar_active: Rgba,
    /// 悬浮条左侧 6 点抓手
    pub toolbar_grip: Rgba,
    /// 主文字与图标前景色（Solarized `#3B3832` / 办公净白 `#18181B`）
    pub toolbar_icon: Rgba,
    /// 禁用态文字与图标色（Solarized `#ADA69A` / 办公净白 `#A1A1AA`）
    pub toolbar_icon_disabled: Rgba,
    /// Tooltip 快捷键胶囊底色
    pub tooltip_key_bg: Rgba,
    /// 次级正文颜色（Solarized `#7A7469` / 办公净白 `#71717A`）
    pub text_muted: Rgba,
    /// 辅助提示、禁用/占位文字颜色（Solarized `#ADA69A` / 办公净白 `#A1A1AA`）
    pub text_hint: Rgba,
    /// 用户自选主题强调色
    pub accent: Rgba,
    /// 强调色悬停态
    pub accent_hover: Rgba,
    /// 强调色半透明高亮（辅助线、滑块激活光环）
    pub accent_soft: Rgba,
    /// 卡片悬停高亮边框
    pub card_hover_border: Rgba,
    /// 强调色填充按钮上的高对比文字/对勾色（Solarized `#FBF6EA` / 办公净白 `#FFFFFF`）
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
            header_bg,
            control_bg,
            divider,
            border,
            control_border,
            focus_border,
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
                Rgba::new(0xFB, 0xF6, 0xEA, 0xFF), // surface: #FBF6EA
                Rgba::new(0xFB, 0xF6, 0xEA, 0xFF), // canvas_bg: #FBF6EA
                Rgba::new(0xF3, 0xEC, 0xE0, 0xFF), // header_bg: #F3ECE0
                Rgba::new(0xF5, 0xEF, 0xE3, 0xFF), // control_bg: #F5EFE3
                Rgba::new(0xDF, 0xD6, 0xC5, 0xFF), // divider: #DFD6C5
                Rgba::new(0xDF, 0xD6, 0xC5, 0xFF), // border: #DFD6C5
                Rgba::new(0xDF, 0xD6, 0xC5, 0xFF), // control_border: #DFD6C5
                Rgba::new(0xB8, 0xAE, 0x9C, 0xFF), // focus_border: #B8AE9C
                Rgba::new(0xFB, 0xF6, 0xEA, 0xFC), // toolbar_bg: #FBF6EA
                Rgba::new(0xEA, 0xE2, 0xD3, 0xFF), // toolbar_hover: #EAE2D3
                Rgba::new(0xB8, 0xAE, 0x9C, 0xFF), // toolbar_grip
                Rgba::new(0x3B, 0x38, 0x32, 0xFF), // toolbar_icon (main text): #3B3832
                Rgba::new(0xAD, 0xA6, 0x9A, 0xFF), // disabled: #ADA69A
                Rgba::new(0xF5, 0xEF, 0xE3, 0xFF), // tooltip_key_bg
                Rgba::new(0x7A, 0x74, 0x69, 0xFF), // text_muted: #7A7469
                Rgba::new(0xAD, 0xA6, 0x9A, 0xFF), // text_hint: #ADA69A
                Rgba::new(0xA6, 0x3E, 0x3A, 0xFF),
                Rgba::new(0xF5, 0xE6, 0xE1, 0xFF),
                Rgba::new(0x9E, 0x42, 0x3D, 0xFF),
                Rgba::new(0x88, 0x37, 0x33, 0xFF),
                Rgba::new(0x3E, 0x7A, 0x56, 0xFF),
                Rgba::new(0xE8, 0xEF, 0xE3, 0xFF),
                Rgba::new(0x35, 0x68, 0x49, 0xFF),
            ),
            ThemePreset::OfficeLight => (
                Rgba::new(0xFF, 0xFF, 0xFF, 0xFF), // surface: #FFFFFF
                Rgba::new(0xFF, 0xFF, 0xFF, 0xFF), // canvas_bg: #FFFFFF
                Rgba::new(0xF7, 0xF7, 0xF8, 0xFF), // header_bg: #F7F7F8
                Rgba::new(0xF3, 0xF4, 0xF6, 0xFF), // control_bg: #F3F4F6
                Rgba::new(0xE5, 0xE7, 0xEB, 0xFF), // divider: #E5E7EB
                Rgba::new(0xE5, 0xE7, 0xEB, 0xFF), // border: #E5E7EB
                Rgba::new(0xE5, 0xE7, 0xEB, 0xFF), // control_border: #E5E7EB
                Rgba::new(0x9C, 0xA3, 0xAF, 0xFF), // focus_border: #9CA3AF
                Rgba::new(0xFF, 0xFF, 0xFF, 0xFC), // toolbar_bg: #FFFFFF
                Rgba::new(0xEA, 0xEC, 0xEF, 0xFF), // toolbar_hover: #EAECEF
                Rgba::new(0x9C, 0xA3, 0xAF, 0xFF), // toolbar_grip
                Rgba::new(0x18, 0x18, 0x1B, 0xFF), // toolbar_icon (main text): #18181B
                Rgba::new(0xA1, 0xA1, 0xAA, 0xFF), // disabled: #A1A1AA
                Rgba::new(0xF3, 0xF4, 0xF6, 0xFF), // tooltip_key_bg
                Rgba::new(0x71, 0x71, 0x7A, 0xFF), // text_muted: #71717A
                Rgba::new(0xA1, 0xA1, 0xAA, 0xFF), // text_hint: #A1A1AA
                Rgba::new(0xB4, 0x3C, 0x3C, 0xFF),
                Rgba::new(0xFA, 0xEC, 0xEC, 0xFF),
                Rgba::new(0xA8, 0x3B, 0x3B, 0xFF),
                Rgba::new(0x91, 0x30, 0x30, 0xFF),
                Rgba::new(0x2F, 0x7D, 0x57, 0xFF),
                Rgba::new(0xEB, 0xF5, 0xEF, 0xFF),
                Rgba::new(0x27, 0x6A, 0x49, 0xFF),
            ),
        };

        let lum = relative_luminance(accent);
        let accent_hover = if lum < 0.14 {
            mix_rgb(accent, PURE_WHITE, 0.14)
        } else {
            mix_rgb(accent, Rgba::new(0x10, 0x16, 0x1E, 0xFF), 0.14)
        };
        let on_accent = if lum > 0.62 { toolbar_icon } else { surface };
        let toolbar_active = mix_rgb(surface, accent, 0.12);
        let accent_soft = Rgba::new(accent.r, accent.g, accent.b, 0x58);
        let card_hover_border = focus_border;
        let pin_border = mix_rgb(accent, PURE_WHITE, 0.08);
        let pin_border_hover = mix_rgb(accent, PURE_WHITE, 0.24);
        let pin_glow = accent;
        let pin_glow_hover = mix_rgb(accent, PURE_WHITE, 0.12);

        Self {
            preset,
            surface,
            canvas_bg,
            header_bg,
            control_bg,
            divider,
            border,
            control_border,
            focus_border,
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
    pub const fn control_bg_colorref(self) -> u32 {
        (self.control_bg.r as u32)
            | ((self.control_bg.g as u32) << 8)
            | ((self.control_bg.b as u32) << 16)
    }

    #[inline]
    pub const fn header_colorref(self) -> u32 {
        (self.header_bg.r as u32)
            | ((self.header_bg.g as u32) << 8)
            | ((self.header_bg.b as u32) << 16)
    }

    #[inline]
    pub const fn border_colorref(self) -> u32 {
        (self.border.r as u32) | ((self.border.g as u32) << 8) | ((self.border.b as u32) << 16)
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
        parse_accent_hex(DEFAULT_ACCENT_HEX).unwrap_or(Rgba::new(0x5C, 0x6B, 0x73, 0xFF));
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
        .or_else(|| parse_accent_hex(preset.default_accent_hex()))
        .unwrap_or(Rgba::new(0x5C, 0x6B, 0x73, 0xFF));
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
            tooltip_radius: 8.0 * s,
            tooltip_gap: (8.0 * s).round() as i32,
            tooltip_pad_x: (10.0 * s).round() as i32,
            tooltip_key_h: (20.0 * s).round() as i32,
            tooltip_key_radius: 5.0 * s,
            popover_radius: 8.0 * s,
            popover_pad: (7.0 * s).round() as i32,
            popover_title_h: (26.0 * s).round() as i32,
            popover_row_h: (32.0 * s).round() as i32,
            popover_row_gap: (2.0 * s).round() as i32,
            popover_arrow_h: 6.5 * s,
            popover_arrow_half_w: 6.5 * s,
            popover_shadow_pad: (6.0 * s).round() as i32,
            popover_gap: (4.0 * s).round() as i32,
        }
    }
}

/// 设置中心、截图历史等独立面板窗口共享的布局与圆角规范（增大留白、统一 1px 细线极简风格）。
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
            sidebar_w: (212.0 * s).round() as i32,
            content_pad: (32.0 * s).round() as i32,
            card_radius: 10.0 * s,
            card_pad_x: (24.0 * s).round() as i32,
            card_pad_y: (16.0 * s).round() as i32,
            row_h: (56.0 * s).round() as i32,
            ctrl_radius: 6.0 * s,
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
    fn solarized_light_and_office_light_match_minimalist_palette() {
        let sol_accent = parse_accent_hex("#5C6B73").unwrap();
        let sol = ThemeTokens::build(ThemePreset::SolarizedLight, sol_accent);
        assert_eq!(sol.surface, Rgba::new(0xFB, 0xF6, 0xEA, 0xFF));
        assert_eq!(sol.header_bg, Rgba::new(0xF3, 0xEC, 0xE0, 0xFF));
        assert_eq!(sol.control_bg, Rgba::new(0xF5, 0xEF, 0xE3, 0xFF));
        assert_eq!(sol.border, Rgba::new(0xDF, 0xD6, 0xC5, 0xFF));
        assert_eq!(sol.focus_border, Rgba::new(0xB8, 0xAE, 0x9C, 0xFF));
        assert_eq!(sol.toolbar_icon, Rgba::new(0x3B, 0x38, 0x32, 0xFF));
        assert_eq!(sol.text_muted, Rgba::new(0x7A, 0x74, 0x69, 0xFF));
        assert_eq!(sol.on_accent, Rgba::new(0xFB, 0xF6, 0xEA, 0xFF));

        let off_accent = parse_accent_hex("#27272A").unwrap();
        let off = ThemeTokens::build(ThemePreset::OfficeLight, off_accent);
        assert_eq!(off.surface, Rgba::new(0xFF, 0xFF, 0xFF, 0xFF));
        assert_eq!(off.header_bg, Rgba::new(0xF7, 0xF7, 0xF8, 0xFF));
        assert_eq!(off.control_bg, Rgba::new(0xF3, 0xF4, 0xF6, 0xFF));
        assert_eq!(off.border, Rgba::new(0xE5, 0xE7, 0xEB, 0xFF));
        assert_eq!(off.on_accent, PURE_WHITE);
    }

    #[test]
    fn bright_custom_accent_uses_dark_on_accent_text() {
        let light = parse_accent_hex("#F2C94C").unwrap();
        let t = ThemeTokens::build(ThemePreset::OfficeLight, light);
        assert_eq!(t.on_accent, Rgba::new(0x18, 0x18, 0x1B, 0xFF));
    }

    #[test]
    fn accent_hex_normalization_accepts_with_or_without_hash() {
        assert_eq!(normalize_accent_hex(" 5c6b73 ").as_deref(), Some("#5C6B73"));
        assert_eq!(normalize_accent_hex("#4a6572").as_deref(), Some("#4A6572"));
        assert!(normalize_accent_hex("#GGGGGG").is_none());
        assert!(normalize_accent_hex("#12345").is_none());
    }
}
