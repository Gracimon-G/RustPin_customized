//! 主工具栏、PixPin 风格下拉切换菜单、二级样式条与活动图形/折线控点渲染。
//!
//! 每个绘图组件同时提供对应的 collect_*_bounds 外包脏区计算函数，与增量渲染器严格对齐，
//! 保证悬浮气泡、投影与弹层三角箭头在局部 BitBlt 刷新时零残影、零裁剪。

use rustpin_core::{PhysicalPoint, PhysicalRect, Rgba};

use crate::canvas::{ArrowStyle, LineStyle, ShapeKind, StrokeMode, ToolKind};
use crate::floating_ui::{draw_tooltip_card, measure_tooltip};
use crate::icons::{
    draw_checkmark_icon, draw_chevron_icon, draw_corner_radius_icon, draw_mode_brush_icon,
    draw_mode_rect_icon, draw_opacity_icon, draw_shape_ellipse_icon, draw_shape_rect_icon,
    draw_spacing_icon, draw_text_bold_icon, draw_text_italic_icon, draw_text_outline_icon,
    draw_thickness_icon, draw_toolbar_icon, fill_triangle_aa,
};
use crate::session::{
    CaptureSession, DragMode, PopupLayout, ResizeHandle, ShapeHit, SliderTarget, StylePopover,
    StyleWidget, TextBoxHit, ToolbarAction, ToolbarMenu,
};
use crate::text::{measure_text_width, TextAlign, TextRun, TextStyle};
use crate::theme::{self, ToolbarTheme, GLASS_BG, GLASS_BORDER, PURE_WHITE, TEXT_PRIMARY};

use super::color_picker::draw_swatch_checkerboard;
use super::surface::Surface;
use super::{push_clamped, shadow_bounds};
#[allow(clippy::too_many_arguments)]
pub(super) fn collect_active_shape_bounds(
    session: &CaptureSession,
    kind: ShapeKind,
    rect: PhysicalRect,
    corner_radius: f32,
    mb: PhysicalRect,
    scale: f32,
    mon_local: PhysicalRect,
    out: &mut Vec<PhysicalRect>,
) {
    let handle_sz = (7.2 * scale).round().max(6.0) as i32;
    let half = handle_sz / 2;
    let pad = 3;
    let side = (handle_sz + pad * 2) as u32;
    for handle in ResizeHandle::ALL {
        let hp = handle.position_on(rect);
        push_clamped(
            out,
            PhysicalRect::new(
                hp.x - mb.x - half - pad,
                hp.y - mb.y - half - pad,
                side,
                side,
            ),
            mon_local,
        );
    }

    if kind == ShapeKind::Rect {
        if let Some(cp) = session.active_shape_corner_handle() {
            let lx = cp.x - mb.x;
            let ly = cp.y - mb.y;
            let kpad = (8.2 * scale + 3.0).ceil() as i32;
            push_clamped(
                out,
                PhysicalRect::new(
                    lx - kpad,
                    ly - kpad,
                    (kpad * 2 + 1) as u32,
                    (kpad * 2 + 1) as u32,
                ),
                mon_local,
            );
            let dragging = session.drag == DragMode::AdjustingCornerRadius;
            let hovering = dragging
                || session.hit_active_shape(session.cursor) == Some(ShapeHit::CornerRadius);
            if hovering {
                let right_x = rect.right() - mb.x;
                let x0 = lx.min(right_x) - 3;
                let x1 = lx.max(right_x) + 3;
                let lh = (3.0 * scale).ceil().max(4.0) as i32;
                push_clamped(
                    out,
                    PhysicalRect::new(x0, ly - lh, (x1 - x0).max(1) as u32, (lh * 2 + 1) as u32),
                    mon_local,
                );
            }
            if dragging {
                let max_r = (rect.width.min(rect.height) / 2).min(200);
                let cur_r = corner_radius.round() as u32;
                let badge = if cur_r >= max_r && max_r > 0 {
                    format!("圆角 {cur_r}px · 最大")
                } else {
                    format!("圆角 {cur_r}px")
                };
                let bw = (measure_text_width(&badge, TextStyle::UiCaption, scale).ceil() as i32
                    + (16.0 * scale).round() as i32)
                    .max((72.0 * scale).round() as i32);
                let bh = (24.0 * scale).round() as i32;
                let bx = (lx - bw / 2).clamp(8, (mb.width as i32 - bw - 8).max(8));
                let by = (ly - bh - (12.0 * scale).round() as i32).max(8);
                let br = PhysicalRect::new(bx, by, bw as u32, bh as u32);
                push_clamped(
                    out,
                    shadow_bounds(br, (2.0 * scale).round() as i32),
                    mon_local,
                );
            }
        }
    }
}

pub(super) fn collect_polyline_handle_bounds(
    points: &[PhysicalPoint],
    mb: PhysicalRect,
    scale: f32,
    mon_local: PhysicalRect,
    out: &mut Vec<PhysicalRect>,
) {
    let pad = (5.0 * scale + 3.0).ceil() as i32;
    let side = (pad * 2 + 1) as u32;
    for &pt in points {
        push_clamped(
            out,
            PhysicalRect::new(pt.x - mb.x - pad, pt.y - mb.y - pad, side, side),
            mon_local,
        );
    }
}

pub(super) fn collect_text_box_handle_bounds(
    rect: PhysicalRect,
    mb: PhysicalRect,
    scale: f32,
    mon_local: PhysicalRect,
    out: &mut Vec<PhysicalRect>,
) {
    let pad = (6.0 * scale + 3.0).ceil() as i32;
    let expanded = PhysicalRect::new(
        rect.x - mb.x - pad,
        rect.y - mb.y - pad,
        (rect.width as i32 + pad * 2).max(1) as u32,
        (rect.height as i32 + pad * 2).max(1) as u32,
    );
    push_clamped(out, expanded, mon_local);
}

pub(super) fn collect_toolbar_bounds(
    session: &CaptureSession,
    layout: &crate::session::ToolbarLayout,
    mb: PhysicalRect,
    scale: f32,
    mon_local: PhysicalRect,
    out: &mut Vec<PhysicalRect>,
) {
    let bar_local = PhysicalRect::new(
        layout.bar_rect.x - mb.x,
        layout.bar_rect.y - mb.y,
        layout.bar_rect.width,
        layout.bar_rect.height,
    );
    push_clamped(
        out,
        shadow_bounds(bar_local, (3.0 * scale).round() as i32),
        mon_local,
    );

    if let Some(menu) = session.toolbar_menu_layout() {
        let menu_local = PhysicalRect::new(
            menu.rect.x - mb.x,
            menu.rect.y - mb.y,
            menu.rect.width,
            menu.rect.height,
        );
        push_clamped(
            out,
            shadow_bounds(menu_local, (3.5 * scale).round() as i32),
            mon_local,
        );
        return;
    }

    if let Some(hovered_action) = session.hovered_action {
        let anchor_local = if hovered_action == ToolbarAction::ToggleArrowMenu {
            Some(PhysicalRect::new(
                layout.arrow_chevron_rect.x - mb.x,
                layout.arrow_chevron_rect.y - mb.y,
                layout.arrow_chevron_rect.width,
                layout.arrow_chevron_rect.height,
            ))
        } else if hovered_action == ToolbarAction::ToggleTextMenu {
            Some(PhysicalRect::new(
                layout.text_chevron_rect.x - mb.x,
                layout.text_chevron_rect.y - mb.y,
                layout.text_chevron_rect.width,
                layout.text_chevron_rect.height,
            ))
        } else {
            layout
                .buttons
                .iter()
                .find(|b| b.action == hovered_action)
                .map(|btn| {
                    PhysicalRect::new(
                        btn.rect.x - mb.x,
                        btn.rect.y - mb.y,
                        btn.rect.width,
                        btn.rect.height,
                    )
                })
        };
        if let Some(btn_local) = anchor_local {
            let theme = ToolbarTheme::for_scale(scale);
            let (label, keys) = hovered_action.tooltip_parts();
            if !label.is_empty() {
                let (tip_w, tip_h, _, _) = measure_tooltip(label, keys, scale);
                let tip_x = (btn_local.x + btn_local.width as i32 / 2 - tip_w / 2)
                    .clamp(8, (mb.width as i32 - tip_w - 8).max(8));
                let tip_gap = theme.tooltip_gap;
                let tip_y = if bar_local.y - tip_gap - tip_h >= 4 {
                    bar_local.y - tip_gap - tip_h
                } else {
                    (bar_local.bottom() + tip_gap).min((mb.height as i32 - tip_h - 4).max(4))
                };
                let tip_rect = PhysicalRect::new(tip_x, tip_y, tip_w as u32, tip_h as u32);
                push_clamped(
                    out,
                    shadow_bounds(tip_rect, (2.5 * scale).round() as i32),
                    mon_local,
                );
            }
        }
    }
}

pub(super) fn collect_style_bar_bounds(
    layout: &crate::session::StyleBarLayout,
    popup: Option<&PopupLayout>,
    mb: PhysicalRect,
    scale: f32,
    mon_local: PhysicalRect,
    out: &mut Vec<PhysicalRect>,
) {
    let bar_local = PhysicalRect::new(
        layout.bar_rect.x - mb.x,
        layout.bar_rect.y - mb.y,
        layout.bar_rect.width,
        layout.bar_rect.height,
    );
    push_clamped(
        out,
        shadow_bounds(bar_local, (2.5 * scale).round() as i32),
        mon_local,
    );

    if let Some(pop) = popup {
        let (gr, extra_caret) = match pop {
            PopupLayout::LineStyles { rect, .. }
            | PopupLayout::ArrowStyles { rect, .. }
            | PopupLayout::StepFormats { rect, .. }
            | PopupLayout::MosaicEffects { rect, .. } => (*rect, 0),
            PopupLayout::Slider { rect, .. } => (*rect, (5.5 * scale).round().max(4.0) as i32 + 3),
        };
        let local_pop = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
        let mut sb = shadow_bounds(local_pop, (3.0 * scale).round() as i32);
        if extra_caret > 0 {
            sb = PhysicalRect::new(
                sb.x,
                sb.y - extra_caret,
                sb.width,
                sb.height + (extra_caret * 2) as u32,
            );
        }
        push_clamped(out, sb, mon_local);
    }
}

pub(super) fn draw_toolbar(
    surface: &mut Surface<'_>,
    session: &CaptureSession,
    mb: PhysicalRect,
    scale: f32,
    texts: &mut Vec<TextRun>,
) {
    let Some(layout) = session.toolbar_layout() else {
        return;
    };
    let bar_global = layout.bar_rect;
    if bar_global.intersect(&mb).is_none() {
        return;
    }

    let bar_local = PhysicalRect::new(
        bar_global.x - mb.x,
        bar_global.y - mb.y,
        bar_global.width,
        bar_global.height,
    );
    let theme = ToolbarTheme::for_scale(scale);
    let th = theme::current();
    let radius = theme.bar_radius;
    let btn_radius = theme.btn_radius;

    surface.fill_rounded_rect(bar_local, radius, th.toolbar_bg);
    surface.stroke_rounded_rect(bar_local, radius, theme.border_width, th.border);

    // 左侧 6 点抓手装饰。
    let grip_cx = bar_local.x as f32 + 12.0 * scale;
    let grip_cy = bar_local.y as f32 + bar_local.height as f32 * 0.5;
    draw_toolbar_grip(surface, grip_cx, grip_cy, scale);

    // 工具分组竖向分隔线。
    let div_y = bar_local.y + (9.0 * scale).round() as i32;
    let div_h = (bar_local.height as i32 - (18.0 * scale).round() as i32).max(4);
    for div_gx in layout.dividers {
        surface.fill_rect(div_gx - mb.x, div_y, 1, div_h, th.border);
    }

    let mut hovered_btn = None;
    for btn in layout.buttons {
        let local = PhysicalRect::new(
            btn.rect.x - mb.x,
            btn.rect.y - mb.y,
            btn.rect.width,
            btn.rect.height,
        );
        let active = matches!(
            btn.action,
            ToolbarAction::Tool(t) if session.canvas.active_tool == Some(t)
        );
        let disabled = btn.action == ToolbarAction::Undo && !session.canvas.can_undo();
        let hovered = session.hovered_action == Some(btn.action);

        if active {
            surface.fill_rounded_rect(local, btn_radius, th.toolbar_active);
        } else if hovered && !disabled {
            surface.fill_rounded_rect(local, btn_radius, th.toolbar_hover);
        }
        if hovered {
            hovered_btn = Some((btn.action, local));
        }

        let icon_color = if active {
            th.accent
        } else if disabled {
            th.toolbar_icon_disabled
        } else {
            th.toolbar_icon
        };
        let cx = local.x as f32 + local.width as f32 * 0.5;
        let cy = local.y as f32 + local.height as f32 * 0.5;
        draw_toolbar_icon(surface, btn.action, cx, cy, theme.icon_scale, icon_color);
    }

    // 箭头/折线 与 文本/水印 组合下拉触发小三角按钮（紧贴槽位右侧，风格对齐 PixPin）。
    for (chev_rect, menu_kind, toggle_action) in [
        (
            layout.arrow_chevron_rect,
            ToolbarMenu::ArrowGroup,
            ToolbarAction::ToggleArrowMenu,
        ),
        (
            layout.text_chevron_rect,
            ToolbarMenu::TextGroup,
            ToolbarAction::ToggleTextMenu,
        ),
    ] {
        let chev_local = PhysicalRect::new(
            chev_rect.x - mb.x,
            chev_rect.y - mb.y,
            chev_rect.width,
            chev_rect.height,
        );
        let is_open = session.toolbar_menu == menu_kind;
        let chev_hovered = session.hovered_action == Some(toggle_action);
        if is_open {
            surface.fill_rounded_rect(chev_local, btn_radius, th.toolbar_active);
        } else if chev_hovered {
            surface.fill_rounded_rect(chev_local, btn_radius, th.toolbar_hover);
            hovered_btn = Some((toggle_action, chev_local));
        }
        draw_chevron_icon(
            surface,
            chev_local.x as f32 + chev_local.width as f32 * 0.5,
            chev_local.y as f32 + chev_local.height as f32 * 0.5,
            scale * 0.92,
            is_open,
            if is_open { th.accent } else { th.text_hint },
        );
    }

    // 打开下拉切换菜单时绘制 PixPin 风格白底圆角选项卡片（不再重叠按钮提示气泡）。
    if let Some(menu) = session.toolbar_menu_layout() {
        let menu_local = PhysicalRect::new(
            menu.rect.x - mb.x,
            menu.rect.y - mb.y,
            menu.rect.width,
            menu.rect.height,
        );
        let menu_radius = 10.0 * scale;
        let th = theme::current();
        surface.fill_rounded_rect(menu_local, menu_radius, th.toolbar_bg);
        surface.stroke_rounded_rect(menu_local, menu_radius, theme.border_width, th.border);

        let group_tool = match menu.kind {
            ToolbarMenu::ArrowGroup => session.arrow_group_tool,
            ToolbarMenu::TextGroup => session.text_group_tool,
            ToolbarMenu::None => session.arrow_group_tool,
        };
        for (kind, label, shortcut, gr) in menu.items {
            let lr = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
            let is_active = session.canvas.active_tool == Some(kind)
                || (session.canvas.active_tool.is_none() && group_tool == kind);
            let is_hov = matches!(
                session.hovered_action,
                Some(ToolbarAction::SelectArrowGroupTool(k) | ToolbarAction::SelectTextGroupTool(k)) if k == kind
            );
            if is_active {
                surface.fill_rounded_rect(lr, 8.0 * scale, th.toolbar_active);
            } else if is_hov {
                surface.fill_rounded_rect(lr, 8.0 * scale, th.toolbar_hover);
            }

            let icon_color = if is_active {
                th.accent
            } else {
                th.toolbar_icon
            };
            let icon_cx = lr.x as f32 + 19.0 * scale;
            let icon_cy = lr.y as f32 + lr.height as f32 * 0.5;
            draw_toolbar_icon(
                surface,
                ToolbarAction::Tool(kind),
                icon_cx,
                icon_cy,
                scale * 1.05,
                icon_color,
            );

            let label_x = lr.x + (36.0 * scale).round() as i32;
            let shortcut_w = (54.0 * scale).round() as i32;
            let label_w = (lr.width as i32
                - (36.0 * scale).round() as i32
                - shortcut_w
                - (8.0 * scale).round() as i32)
                .max(32);
            texts.push(TextRun {
                x: label_x,
                y: lr.y,
                width: label_w,
                height: lr.height as i32,
                text: label.into(),
                style: TextStyle::UiRegular,
                align: TextAlign::Left,
                color: icon_color,
            });
            texts.push(TextRun {
                x: lr.right() - shortcut_w - (8.0 * scale).round() as i32,
                y: lr.y,
                width: shortcut_w,
                height: lr.height as i32,
                text: shortcut.into(),
                style: TextStyle::UiCaption,
                align: TextAlign::Center,
                color: th.text_hint,
            });
        }
        return;
    }

    if let Some((action, btn_local)) = hovered_btn {
        let (label, keys) = action.tooltip_parts();
        if !label.is_empty() {
            let (tip_w, tip_h, _, _) = measure_tooltip(label, keys, scale);
            let tip_x = (btn_local.x + btn_local.width as i32 / 2 - tip_w / 2)
                .clamp(8, (mb.width as i32 - tip_w - 8).max(8));
            let tip_gap = theme.tooltip_gap;
            let tip_y = if bar_local.y - tip_gap - tip_h >= 4 {
                bar_local.y - tip_gap - tip_h
            } else {
                (bar_local.bottom() + tip_gap).min((mb.height as i32 - tip_h - 4).max(4))
            };

            let tip_rect = PhysicalRect::new(tip_x, tip_y, tip_w as u32, tip_h as u32);
            draw_tooltip_card(surface, tip_rect, label, keys, scale, true, texts);
        }
    }
}

pub(super) fn draw_style_bar(
    surface: &mut Surface<'_>,
    session: &CaptureSession,
    mb: PhysicalRect,
    scale: f32,
    texts: &mut Vec<TextRun>,
) {
    let Some(layout) = session.style_bar_layout() else {
        return;
    };
    let bar_global = layout.bar_rect;
    if bar_global.intersect(&mb).is_none() {
        return;
    }

    let th = theme::current();
    let bar_local = PhysicalRect::new(
        bar_global.x - mb.x,
        bar_global.y - mb.y,
        bar_global.width,
        bar_global.height,
    );
    let radius = 10.0 * scale;
    let swatch_r = 7.0 * scale;

    surface.fill_rounded_rect(bar_local, radius, th.toolbar_bg);
    surface.stroke_rounded_rect(bar_local, radius, 1.0, th.border);

    let div_y = bar_local.y + (8.0 * scale).round() as i32;
    let div_h = (bar_local.height as i32 - (16.0 * scale).round() as i32).max(4);
    for dx in layout.dividers {
        surface.fill_rect(dx - mb.x, div_y, 1, div_h, th.border);
    }

    for item in layout.items {
        let local = PhysicalRect::new(
            item.rect.x - mb.x,
            item.rect.y - mb.y,
            item.rect.width,
            item.rect.height,
        );
        let cx = local.x as f32 + local.width as f32 * 0.5;
        let cy = local.y as f32 + local.height as f32 * 0.5;
        let is_hovered = session.hovered_style == Some(item.widget);

        match item.widget {
            StyleWidget::ShapeRect => {
                let active = session.canvas.shape_kind == ShapeKind::Rect;
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_shape_rect_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::ShapeEllipse => {
                let active = session.canvas.shape_kind == ShapeKind::Ellipse;
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_shape_ellipse_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::ShapeFill => {
                let filled = session.canvas.shape_filled;
                let box_sz = (15.0 * scale).round() as u32;
                let bx = local.x + (3.0 * scale).round() as i32;
                let by = local.y + (local.height as i32 - box_sz as i32) / 2;
                let box_rc = PhysicalRect::new(bx, by, box_sz, box_sz);
                if filled {
                    surface.fill_rounded_rect(box_rc, 4.0 * scale, th.accent);
                    let mcx = bx as f32 + box_sz as f32 * 0.5;
                    let mcy = by as f32 + box_sz as f32 * 0.5;
                    draw_checkmark_icon(surface, mcx, mcy, box_sz as f32 * 0.85, th.on_accent);
                } else {
                    surface.stroke_rounded_rect(box_rc, 4.0 * scale, 1.4 * scale, th.toolbar_grip);
                }
                texts.push(TextRun {
                    x: bx + box_sz as i32 + (4.0 * scale).round() as i32,
                    y: local.y,
                    width: (local.width as i32 - box_sz as i32 - (6.0 * scale).round() as i32)
                        .max(20),
                    height: local.height as i32,
                    text: "填充".into(),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Left,
                    color: if filled { th.accent } else { th.toolbar_icon },
                });
            }
            StyleWidget::LineStylePill => {
                surface.fill_rounded_rect(local, local.height as f32 * 0.5, th.toolbar_hover);
                draw_line_style_preview(
                    surface,
                    local.x as f32 + 10.0 * scale,
                    local.right() as f32 - 22.0 * scale,
                    cy,
                    session.canvas.line_style,
                    (1.6 * scale).max(1.4),
                    th.toolbar_icon,
                );
                draw_chevron(
                    surface,
                    local.right() as f32 - 12.0 * scale,
                    cy,
                    scale,
                    session.style_popover == StylePopover::LineStyle,
                );
            }
            StyleWidget::ArrowStylePill => {
                surface.fill_rounded_rect(local, local.height as f32 * 0.5, th.toolbar_hover);
                draw_arrow_style_preview(
                    surface,
                    local.x as f32 + 10.0 * scale,
                    local.right() as f32 - 22.0 * scale,
                    cy,
                    session.canvas.arrow_style,
                    (1.6 * scale).max(1.4),
                    th.toolbar_icon,
                );
                draw_chevron(
                    surface,
                    local.right() as f32 - 12.0 * scale,
                    cy,
                    scale,
                    session.style_popover == StylePopover::ArrowStyle,
                );
            }
            StyleWidget::ThicknessBtn => {
                let active = session.style_popover == StylePopover::Slider(SliderTarget::MainSize);
                let icon_color = if active || is_hovered {
                    th.accent
                } else {
                    th.toolbar_icon
                };
                draw_thickness_icon(
                    surface,
                    local.x as f32 + 11.0 * scale,
                    cy,
                    scale,
                    icon_color,
                );
                let vx = local.x + (23.0 * scale).round() as i32;
                let vw = (local.width as i32 - (23.0 * scale).round() as i32).max(26);
                let vrc = PhysicalRect::new(vx, local.y, vw as u32, local.height);
                surface.fill_rounded_rect(
                    vrc,
                    6.0 * scale,
                    if active || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: vrc.x,
                    y: vrc.y,
                    width: vrc.width as i32,
                    height: vrc.height as i32,
                    text: format!("{}", session.canvas.current_size_value()),
                    style: TextStyle::UiValue,
                    align: TextAlign::Center,
                    color: if active { th.accent } else { th.toolbar_icon },
                });
            }
            StyleWidget::CornerRadiusBtn => {
                let active =
                    session.style_popover == StylePopover::Slider(SliderTarget::CornerRadius);
                let icon_color = if active || is_hovered {
                    th.accent
                } else {
                    th.toolbar_icon
                };
                draw_corner_radius_icon(
                    surface,
                    local.x as f32 + 11.5 * scale,
                    cy,
                    scale,
                    icon_color,
                );
                let vx = local.x + (24.0 * scale).round() as i32;
                let vw = (local.width as i32 - (24.0 * scale).round() as i32).max(28);
                let vrc = PhysicalRect::new(vx, local.y, vw as u32, local.height);
                surface.fill_rounded_rect(
                    vrc,
                    6.0 * scale,
                    if active || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: vrc.x,
                    y: vrc.y,
                    width: vrc.width as i32,
                    height: vrc.height as i32,
                    text: format!("{}", session.canvas.shape_corner_radius),
                    style: TextStyle::UiValue,
                    align: TextAlign::Center,
                    color: if active { th.accent } else { th.toolbar_icon },
                });
            }
            StyleWidget::TextBold => {
                let active = session.canvas.text_bold;
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_text_bold_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::TextItalic => {
                let active = session.canvas.text_italic;
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_text_italic_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::TextOutline => {
                let active = session.canvas.text_outline;
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_text_outline_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::FontSizeBtn => {
                let active = session.style_popover == StylePopover::Slider(SliderTarget::MainSize);
                surface.fill_rounded_rect(
                    local,
                    local.height as f32 * 0.5,
                    if active || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: local.x + (4.0 * scale).round() as i32,
                    y: local.y,
                    width: (local.width as i32 - (22.0 * scale).round() as i32).max(24),
                    height: local.height as i32,
                    text: format!("{}", session.canvas.current_size_value()),
                    style: TextStyle::UiValue,
                    align: TextAlign::Center,
                    color: if active { th.accent } else { th.toolbar_icon },
                });
                draw_chevron(
                    surface,
                    local.right() as f32 - 11.0 * scale,
                    cy,
                    scale,
                    active,
                );
            }
            StyleWidget::WatermarkTextPill => {
                let editing = session.canvas.editing_watermark;
                surface.fill_rounded_rect(
                    local,
                    6.0 * scale,
                    if editing {
                        th.surface
                    } else if is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                surface.stroke_rounded_rect(
                    local,
                    6.0 * scale,
                    if editing { 1.4 } else { 1.0 },
                    if editing { th.accent } else { th.border },
                );
                let display = if editing {
                    format!("{}|", session.canvas.watermark_text)
                } else if session.canvas.watermark_text.is_empty() {
                    "点击输入水印".into()
                } else {
                    session.canvas.watermark_text.clone()
                };
                texts.push(TextRun {
                    x: local.x + (8.0 * scale).round() as i32,
                    y: local.y,
                    width: (local.width as i32 - (16.0 * scale).round() as i32).max(24),
                    height: local.height as i32,
                    text: display,
                    style: TextStyle::UiCaption,
                    align: TextAlign::LeftEllipsis,
                    color: if session.canvas.watermark_text.is_empty() && !editing {
                        th.text_hint
                    } else {
                        th.toolbar_icon
                    },
                });
            }
            StyleWidget::WatermarkOpacityBtn => {
                let active =
                    session.style_popover == StylePopover::Slider(SliderTarget::WatermarkOpacity);
                let icon_color = if active || is_hovered {
                    th.accent
                } else {
                    th.toolbar_icon
                };
                draw_opacity_icon(
                    surface,
                    local.x as f32 + 11.0 * scale,
                    cy,
                    scale,
                    icon_color,
                );
                let vx = local.x + (23.0 * scale).round() as i32;
                let vw = (local.width as i32 - (23.0 * scale).round() as i32).max(28);
                let vrc = PhysicalRect::new(vx, local.y, vw as u32, local.height);
                surface.fill_rounded_rect(
                    vrc,
                    6.0 * scale,
                    if active || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: vrc.x,
                    y: vrc.y,
                    width: vrc.width as i32,
                    height: vrc.height as i32,
                    text: format!("{}%", session.canvas.watermark_opacity),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Center,
                    color: if active { th.accent } else { th.toolbar_icon },
                });
            }
            StyleWidget::WatermarkAnglePill => {
                surface.fill_rounded_rect(
                    local,
                    local.height as f32 * 0.5,
                    if is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: local.x,
                    y: local.y,
                    width: local.width as i32,
                    height: local.height as i32,
                    text: format!("{}°", session.canvas.watermark_angle),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Center,
                    color: if is_hovered {
                        th.accent
                    } else {
                        th.toolbar_icon
                    },
                });
            }
            StyleWidget::WatermarkSpacingBtn => {
                let active =
                    session.style_popover == StylePopover::Slider(SliderTarget::WatermarkSpacing);
                let icon_color = if active || is_hovered {
                    th.accent
                } else {
                    th.toolbar_icon
                };
                draw_spacing_icon(
                    surface,
                    local.x as f32 + 11.0 * scale,
                    cy,
                    scale,
                    icon_color,
                );
                let vx = local.x + (23.0 * scale).round() as i32;
                let vw = (local.width as i32 - (23.0 * scale).round() as i32).max(26);
                let vrc = PhysicalRect::new(vx, local.y, vw as u32, local.height);
                surface.fill_rounded_rect(
                    vrc,
                    6.0 * scale,
                    if active || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: vrc.x,
                    y: vrc.y,
                    width: vrc.width as i32,
                    height: vrc.height as i32,
                    text: format!("{}", session.canvas.watermark_spacing),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Center,
                    color: if active { th.accent } else { th.toolbar_icon },
                });
            }
            StyleWidget::StepPreview => {
                surface.fill_circle(cx, cy, 12.0 * scale, th.toolbar_icon);
                texts.push(TextRun {
                    x: local.x,
                    y: local.y,
                    width: local.width as i32,
                    height: local.height as i32,
                    text: session
                        .canvas
                        .step_format
                        .format_value(session.canvas.next_step),
                    style: TextStyle::UiValue,
                    align: TextAlign::Center,
                    color: th.surface,
                });
            }
            StyleWidget::StepInc => {
                if is_hovered {
                    surface.fill_rounded_rect(local, 5.0 * scale, th.toolbar_hover);
                }
                draw_chevron(surface, cx, cy, scale, true);
            }
            StyleWidget::StepDec => {
                if is_hovered {
                    surface.fill_rounded_rect(local, 5.0 * scale, th.toolbar_hover);
                }
                draw_chevron(surface, cx, cy, scale, false);
            }
            StyleWidget::StepFormatPill => {
                let open = session.style_popover == StylePopover::StepFormat;
                surface.fill_rounded_rect(
                    local,
                    local.height as f32 * 0.5,
                    if open || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: local.x + (6.0 * scale).round() as i32,
                    y: local.y,
                    width: (local.width as i32 - (22.0 * scale).round() as i32).max(28),
                    height: local.height as i32,
                    text: session.canvas.step_format.preview_label().into(),
                    style: TextStyle::UiValue,
                    align: TextAlign::Center,
                    color: th.accent,
                });
                draw_chevron(
                    surface,
                    local.right() as f32 - 10.0 * scale,
                    cy,
                    scale,
                    open,
                );
            }
            StyleWidget::StepSizeBtn => {
                let active = session.style_popover == StylePopover::Slider(SliderTarget::MainSize);
                let icon_color = if active || is_hovered {
                    th.accent
                } else {
                    th.toolbar_icon
                };
                draw_thickness_icon(
                    surface,
                    local.x as f32 + 11.0 * scale,
                    cy,
                    scale,
                    icon_color,
                );
                let vx = local.x + (23.0 * scale).round() as i32;
                let vw = (local.width as i32 - (23.0 * scale).round() as i32).max(26);
                let vrc = PhysicalRect::new(vx, local.y, vw as u32, local.height);
                surface.fill_rounded_rect(
                    vrc,
                    6.0 * scale,
                    if active || is_hovered {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    },
                );
                texts.push(TextRun {
                    x: vrc.x,
                    y: vrc.y,
                    width: vrc.width as i32,
                    height: vrc.height as i32,
                    text: format!("{}", session.canvas.step_size),
                    style: TextStyle::UiValue,
                    align: TextAlign::Center,
                    color: if active { th.accent } else { th.toolbar_icon },
                });
            }
            StyleWidget::ModeRect => {
                let active = match session.canvas.active_tool {
                    Some(ToolKind::Mosaic) => session.canvas.mosaic_mode == StrokeMode::Rect,
                    Some(ToolKind::Eraser) => session.canvas.eraser_mode == StrokeMode::Rect,
                    _ => false,
                };
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_mode_rect_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::ModeBrush => {
                let active = match session.canvas.active_tool {
                    Some(ToolKind::Mosaic) => session.canvas.mosaic_mode == StrokeMode::Brush,
                    Some(ToolKind::Eraser) => session.canvas.eraser_mode == StrokeMode::Brush,
                    _ => false,
                };
                let c = if active {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_active);
                    th.accent
                } else {
                    if is_hovered {
                        surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                    }
                    th.toolbar_icon
                };
                draw_mode_brush_icon(surface, cx, cy, scale, c);
            }
            StyleWidget::MosaicEffectPill => {
                surface.fill_rounded_rect(local, local.height as f32 * 0.5, th.toolbar_hover);
                texts.push(TextRun {
                    x: local.x + (8.0 * scale).round() as i32,
                    y: local.y,
                    width: (local.width as i32 - (24.0 * scale).round() as i32).max(28),
                    height: local.height as i32,
                    text: session.canvas.mosaic_effect.label().into(),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Center,
                    color: th.toolbar_icon,
                });
                draw_chevron(
                    surface,
                    local.right() as f32 - 11.0 * scale,
                    cy,
                    scale,
                    session.style_popover == StylePopover::MosaicEffect,
                );
            }
            StyleWidget::InlineMosaicSlider => {
                draw_slider_track(surface, local, scale, 4, 48, session.canvas.mosaic_strength);
            }
            StyleWidget::ClearAllBtn => {
                if is_hovered {
                    surface.fill_rounded_rect(local, 6.0 * scale, th.toolbar_hover);
                }
                texts.push(TextRun {
                    x: local.x,
                    y: local.y,
                    width: local.width as i32,
                    height: local.height as i32,
                    text: "全部清除".into(),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Center,
                    color: th.danger,
                });
            }
            StyleWidget::ActiveSwatch => {
                let active_color = session.canvas.active_display_color();
                let pad = (3.0 * scale).round() as i32;
                let inner = PhysicalRect::new(
                    local.x + pad,
                    local.y + pad,
                    (local.width as i32 - pad * 2).max(4) as u32,
                    (local.height as i32 - pad * 2).max(4) as u32,
                );
                let inner_r = (swatch_r - 1.5 * scale).max(2.0);
                surface.stroke_rainbow_rounded_rect(
                    local,
                    swatch_r + 1.5 * scale,
                    (2.0 * scale).max(1.8),
                );
                if active_color.a < 255 {
                    draw_swatch_checkerboard(surface, inner, inner_r, scale);
                }
                surface.fill_rounded_rect(inner, inner_r, active_color);
                if active_color == PURE_WHITE
                    || (active_color.r > 235 && active_color.g > 235 && active_color.b > 220)
                {
                    surface.stroke_rounded_rect(inner, inner_r, 1.0, th.border);
                }
            }
            StyleWidget::ColorSwatch(i) => {
                let color = session.canvas.palette[i];
                let side = local
                    .width
                    .min(local.height)
                    .min((22.0 * scale).round() as u32);
                let sw = PhysicalRect::new(
                    local.x + (local.width as i32 - side as i32) / 2,
                    local.y + (local.height as i32 - side as i32) / 2,
                    side,
                    side,
                );
                let r = 6.0 * scale;
                if color.a < 255 {
                    draw_swatch_checkerboard(surface, sw, r, scale);
                }
                surface.fill_rounded_rect(sw, r, color);
                if color == PURE_WHITE || (color.r > 235 && color.g > 235 && color.b > 220) {
                    surface.stroke_rounded_rect(sw, r, 1.0, th.border);
                }
                if session.canvas.active_display_color() == color {
                    let pad_ring = (2.0 * scale).round() as i32;
                    let ring = PhysicalRect::new(
                        sw.x - pad_ring,
                        sw.y - pad_ring,
                        sw.width + (pad_ring * 2) as u32,
                        sw.height + (pad_ring * 2) as u32,
                    );
                    surface.stroke_rounded_rect(
                        ring,
                        r + 1.5 * scale,
                        (1.8 * scale).max(1.5),
                        th.accent,
                    );
                }
            }
        }
    }

    draw_style_popup(surface, session, mb, scale, texts);
}

pub(crate) fn draw_chevron(surface: &mut Surface<'_>, cx: f32, cy: f32, scale: f32, up: bool) {
    draw_chevron_icon(surface, cx, cy, scale, up, theme::current().text_hint);
}

fn draw_slider_track(
    surface: &mut Surface<'_>,
    rect: PhysicalRect,
    scale: f32,
    min: u32,
    max: u32,
    value: u32,
) {
    let th = theme::current();
    let track_h = (12.0 * scale).round() as i32;
    let ty = rect.y + (rect.height as i32 - track_h) / 2;
    let tw = rect.width as i32;
    let bg = PhysicalRect::new(rect.x, ty, tw as u32, track_h as u32);
    surface.fill_rounded_rect(bg, track_h as f32 * 0.5, th.toolbar_hover);

    let frac = (value.clamp(min, max) - min) as f32 / (max - min).max(1) as f32;
    let fill_w = ((tw as f32 * frac).round() as i32).max(track_h);
    let fill = PhysicalRect::new(rect.x, ty, fill_w as u32, track_h as u32);
    surface.fill_rounded_rect(fill, track_h as f32 * 0.5, th.accent);

    let knob_r = (track_h as f32 * 0.5 - 1.5 * scale).max(3.5);
    let knob_cx = rect.x as f32 + fill_w as f32 - track_h as f32 * 0.5;
    let knob_cy = ty as f32 + track_h as f32 * 0.5;
    surface.fill_circle(knob_cx, knob_cy, knob_r, PURE_WHITE);
}

fn draw_line_style_preview(
    surface: &mut Surface<'_>,
    x0: f32,
    x1: f32,
    y: f32,
    style: LineStyle,
    w: f32,
    c: Rgba,
) {
    let pattern = style.pattern();
    if pattern.is_empty() {
        surface.draw_line_aa(x0, y, x1, y, w, c);
        return;
    }
    let unit = (w * 1.4).max(2.2);
    let mut x = x0;
    let mut idx = 0usize;
    while x < x1 {
        let seg = (pattern[idx % pattern.len()] * unit).min(x1 - x);
        if idx.is_multiple_of(2) && seg > 0.4 {
            surface.draw_line_aa(x, y, x + seg, y, w, c);
        }
        x += seg;
        idx += 1;
    }
}

fn draw_arrow_style_preview(
    surface: &mut Surface<'_>,
    x0: f32,
    x1: f32,
    y: f32,
    style: ArrowStyle,
    w: f32,
    c: Rgba,
) {
    let head = 5.4 * (w / 1.6);
    let wing = 3.4 * (w / 1.6);
    match style {
        ArrowStyle::Tapered => {
            let mid = (x0 + x1) * 0.5;
            surface.draw_line_aa(x0, y, mid, y, w * 0.55, c);
            surface.draw_line_aa(mid, y, x1 - head * 0.65, y, w * 1.25, c);
            fill_triangle_aa(
                surface,
                (x1, y),
                (x1 - head, y - wing),
                (x1 - head, y + wing),
                0.35,
                c,
            );
        }
        ArrowStyle::OpenSingle => {
            surface.draw_line_aa(x0, y, x1, y, w, c);
            surface.draw_line_aa(x1, y, x1 - head, y - wing, w, c);
            surface.draw_line_aa(x1, y, x1 - head, y + wing, w, c);
        }
        ArrowStyle::OpenDouble => {
            surface.draw_line_aa(x0, y, x1, y, w, c);
            surface.draw_line_aa(x1, y, x1 - head, y - wing, w, c);
            surface.draw_line_aa(x1, y, x1 - head, y + wing, w, c);
            surface.draw_line_aa(x0, y, x0 + head, y - wing, w, c);
            surface.draw_line_aa(x0, y, x0 + head, y + wing, w, c);
        }
        ArrowStyle::FilledSingle => {
            surface.draw_line_aa(x0, y, x1 - head * 0.65, y, w, c);
            fill_triangle_aa(
                surface,
                (x1, y),
                (x1 - head, y - wing),
                (x1 - head, y + wing),
                0.35,
                c,
            );
        }
        ArrowStyle::FilledDouble => {
            surface.draw_line_aa(x0 + head * 0.65, y, x1 - head * 0.65, y, w, c);
            fill_triangle_aa(
                surface,
                (x1, y),
                (x1 - head, y - wing),
                (x1 - head, y + wing),
                0.35,
                c,
            );
            fill_triangle_aa(
                surface,
                (x0, y),
                (x0 + head, y - wing),
                (x0 + head, y + wing),
                0.35,
                c,
            );
        }
        ArrowStyle::Dimension => {
            surface.draw_line_aa(x0, y, x1, y, w, c);
            surface.draw_line_aa(x0, y - wing, x0, y + wing, w, c);
            surface.draw_line_aa(x1, y - wing, x1, y + wing, w, c);
        }
        ArrowStyle::DimensionArrow => {
            surface.draw_line_aa(x0, y, x1, y, w, c);
            surface.draw_line_aa(x0, y - wing, x0, y + wing, w, c);
            surface.draw_line_aa(x1, y - wing, x1, y + wing, w, c);
            surface.draw_line_aa(x1 - 1.5, y, x1 - head, y - wing * 0.85, w, c);
            surface.draw_line_aa(x1 - 1.5, y, x1 - head, y + wing * 0.85, w, c);
            surface.draw_line_aa(x0 + 1.5, y, x0 + head, y - wing * 0.85, w, c);
            surface.draw_line_aa(x0 + 1.5, y, x0 + head, y + wing * 0.85, w, c);
        }
    }
}

fn draw_style_popup(
    surface: &mut Surface<'_>,
    session: &CaptureSession,
    mb: PhysicalRect,
    scale: f32,
    texts: &mut Vec<TextRun>,
) {
    let Some(pop) = session.popup_layout() else {
        return;
    };
    let radius = 10.0 * scale;
    let th = theme::current();

    match pop {
        PopupLayout::LineStyles { rect, items } => {
            let local_pop =
                PhysicalRect::new(rect.x - mb.x, rect.y - mb.y, rect.width, rect.height);
            surface.fill_rounded_rect(local_pop, radius, th.toolbar_bg);
            surface.stroke_rounded_rect(local_pop, radius, 1.0, th.border);
            for (style, gr) in items {
                let lr = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
                let sel = session.canvas.line_style == style;
                let lc = if sel {
                    surface.fill_rounded_rect(lr, 6.0 * scale, th.accent);
                    th.on_accent
                } else {
                    th.toolbar_icon
                };
                draw_line_style_preview(
                    surface,
                    lr.x as f32 + 12.0 * scale,
                    lr.right() as f32 - 12.0 * scale,
                    lr.y as f32 + lr.height as f32 * 0.5,
                    style,
                    (1.8 * scale).max(1.6),
                    lc,
                );
            }
        }
        PopupLayout::ArrowStyles { rect, items } => {
            let local_pop =
                PhysicalRect::new(rect.x - mb.x, rect.y - mb.y, rect.width, rect.height);
            surface.fill_rounded_rect(local_pop, radius, th.toolbar_bg);
            surface.stroke_rounded_rect(local_pop, radius, 1.0, th.border);
            for (style, gr) in items {
                let lr = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
                let sel = session.canvas.arrow_style == style;
                let lc = if sel {
                    surface.fill_rounded_rect(lr, 6.0 * scale, th.accent);
                    th.on_accent
                } else {
                    th.toolbar_icon
                };
                draw_arrow_style_preview(
                    surface,
                    lr.x as f32 + 14.0 * scale,
                    lr.right() as f32 - 14.0 * scale,
                    lr.y as f32 + lr.height as f32 * 0.5,
                    style,
                    (1.7 * scale).max(1.5),
                    lc,
                );
            }
        }
        PopupLayout::StepFormats { rect, items } => {
            let local_pop =
                PhysicalRect::new(rect.x - mb.x, rect.y - mb.y, rect.width, rect.height);
            surface.fill_rounded_rect(local_pop, radius, th.toolbar_bg);
            surface.stroke_rounded_rect(local_pop, radius, 1.0, th.border);
            for (fmt, gr) in items {
                let lr = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
                let sel = session.canvas.step_format == fmt;
                let tc = if sel {
                    surface.fill_rounded_rect(lr, 6.0 * scale, th.accent);
                    th.on_accent
                } else {
                    th.toolbar_icon
                };
                texts.push(TextRun {
                    x: lr.x + (10.0 * scale).round() as i32,
                    y: lr.y,
                    width: lr.width as i32 - (10.0 * scale).round() as i32,
                    height: lr.height as i32,
                    text: fmt.preview_label().into(),
                    style: TextStyle::UiValue,
                    align: TextAlign::Left,
                    color: tc,
                });
            }
        }
        PopupLayout::MosaicEffects { rect, items } => {
            let local_pop =
                PhysicalRect::new(rect.x - mb.x, rect.y - mb.y, rect.width, rect.height);
            surface.fill_rounded_rect(local_pop, radius, th.toolbar_bg);
            surface.stroke_rounded_rect(local_pop, radius, 1.0, th.border);
            for (ef, gr) in items {
                let lr = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
                let sel = session.canvas.mosaic_effect == ef;
                let tc = if sel {
                    surface.fill_rounded_rect(lr, 6.0 * scale, th.accent);
                    th.on_accent
                } else {
                    th.toolbar_icon
                };
                texts.push(TextRun {
                    x: lr.x + (10.0 * scale).round() as i32,
                    y: lr.y,
                    width: lr.width as i32 - (10.0 * scale).round() as i32,
                    height: lr.height as i32,
                    text: ef.label().into(),
                    style: TextStyle::UiCaption,
                    align: TextAlign::Left,
                    color: tc,
                });
            }
        }
        PopupLayout::Slider {
            target,
            rect,
            anchor_x,
            anchor_above,
            label_rect,
            track_rect,
            value_rect,
            presets,
            hint_rect,
            title,
            min,
            max,
            value,
        } => {
            let local_pop =
                PhysicalRect::new(rect.x - mb.x, rect.y - mb.y, rect.width, rect.height);
            surface.fill_rounded_rect(local_pop, radius, th.toolbar_bg);
            surface.stroke_rounded_rect(local_pop, radius, 1.0, th.border);
            draw_popover_caret(
                surface,
                local_pop,
                (anchor_x - mb.x) as f32,
                anchor_above,
                scale,
            );

            texts.push(TextRun {
                x: label_rect.x - mb.x,
                y: label_rect.y - mb.y,
                width: label_rect.width as i32,
                height: label_rect.height as i32,
                text: title.into(),
                style: TextStyle::UiCaption,
                align: TextAlign::Left,
                color: th.toolbar_icon,
            });

            let local_track = PhysicalRect::new(
                track_rect.x - mb.x,
                track_rect.y - mb.y,
                track_rect.width,
                track_rect.height,
            );
            draw_slider_track(surface, local_track, scale, min, max, value);

            let display_val = if target == SliderTarget::CornerRadius {
                session.canvas.shape_corner_radius
            } else {
                value
            };
            texts.push(TextRun {
                x: value_rect.x - mb.x,
                y: value_rect.y - mb.y,
                width: value_rect.width as i32,
                height: value_rect.height as i32,
                text: format!("{display_val}"),
                style: TextStyle::UiValue,
                align: TextAlign::Center,
                color: th.toolbar_icon,
            });

            if !presets.is_empty() {
                let full_r = session
                    .canvas
                    .active_shape()
                    .filter(|(k, _, _)| *k == ShapeKind::Rect)
                    .map(|(_, r, _)| (r.width.min(r.height) / 2).clamp(1, 200))
                    .unwrap_or(100);
                for (label, preset_val, gr) in presets {
                    let lr = PhysicalRect::new(gr.x - mb.x, gr.y - mb.y, gr.width, gr.height);
                    let is_active = match preset_val {
                        Some(v) => session.canvas.shape_corner_radius == v,
                        None => session.canvas.shape_corner_radius >= full_r && full_r > 24,
                    };
                    let is_hov = gr.contains(session.cursor);
                    let bg = if is_active {
                        th.accent
                    } else if is_hov {
                        th.toolbar_active
                    } else {
                        th.toolbar_hover
                    };
                    let tc = if is_active {
                        th.on_accent
                    } else if is_hov {
                        th.accent
                    } else {
                        th.toolbar_icon
                    };
                    surface.fill_rounded_rect(lr, 6.0 * scale, bg);
                    texts.push(TextRun {
                        x: lr.x,
                        y: lr.y,
                        width: lr.width as i32,
                        height: lr.height as i32,
                        text: label.into(),
                        style: TextStyle::UiCaption,
                        align: TextAlign::Center,
                        color: tc,
                    });
                }
            }

            texts.push(TextRun {
                x: hint_rect.x - mb.x,
                y: hint_rect.y - mb.y,
                width: hint_rect.width as i32,
                height: hint_rect.height as i32,
                text: "也可以用滚轮调整。".into(),
                style: TextStyle::UiCaption,
                align: TextAlign::Left,
                color: th.text_hint,
            });
        }
    }
}

/// 在二级样式弹窗顶部或底部绘制指向触发按钮的细边框小三角箭头。
fn draw_popover_caret(
    surface: &mut Surface<'_>,
    pop: PhysicalRect,
    anchor_x: f32,
    point_up: bool,
    scale: f32,
) {
    let th = theme::current();
    let tip_h = (5.5 * scale).round().max(4.0) as i32;
    let half_w = 5.5 * scale;
    let cx = anchor_x.clamp(
        pop.x as f32 + 14.0 * scale,
        (pop.right() as f32 - 14.0 * scale).max(pop.x as f32 + 14.0 * scale),
    );
    let base_y = if point_up { pop.y } else { pop.bottom() - 1 };
    let dir = if point_up { -1 } else { 1 };

    // 逐行填充三角内部（并覆盖底边 1px 边框以消除接缝）
    for step in 0..=tip_h {
        let frac = 1.0 - (step as f32 / tip_h as f32);
        let span = (half_w * frac).round() as i32;
        let y = base_y + dir * step;
        surface.fill_rect(
            cx.round() as i32 - span,
            y,
            (span * 2 + 1).max(1),
            1,
            th.toolbar_bg,
        );
    }
    let tip_y = (base_y + dir * tip_h) as f32;
    surface.draw_line_aa(cx - half_w, base_y as f32, cx, tip_y, 1.0, th.border);
    surface.draw_line_aa(cx + half_w, base_y as f32, cx, tip_y, 1.0, th.border);
}

/// 绘制活动图形的 8 点蓝色方框缩放控点、矩形圆角控点，以及折线绘制/二次编辑时的顶点圆形控点。
pub(super) fn draw_active_shape_handles(
    surface: &mut Surface<'_>,
    session: &CaptureSession,
    mb: PhysicalRect,
    scale: f32,
    texts: &mut Vec<TextRun>,
) {
    let th = theme::current();
    let Some((kind, rect, corner_radius)) = session.canvas.active_shape() else {
        if let Some(edit) = &session.canvas.editing_text {
            let r = edit.rect;
            if r.intersect(&mb).is_some() {
                let lx = r.x - mb.x;
                let ly = r.y - mb.y;
                let lw = r.width as i32;
                let lh = r.height as i32;
                let dash = (4.0 * scale).round().max(3.0) as i32;
                let gap = (3.0 * scale).round().max(2.0) as i32;
                let step = dash + gap;
                let line_c = th.accent;
                let halo_c = Rgba::new(0xFF, 0xFF, 0xFF, 0xB8);

                // 上下 1px 细虚线控制框
                let mut sx = 0;
                while sx < lw {
                    let seg = (lw - sx).min(dash);
                    surface.fill_rect(lx + sx, ly, seg, 1, line_c);
                    surface.fill_rect(lx + sx, ly + lh - 1, seg, 1, line_c);
                    if sx + seg < lw {
                        let gseg = (lw - sx - seg).min(gap);
                        surface.fill_rect(lx + sx + seg, ly, gseg, 1, halo_c);
                        surface.fill_rect(lx + sx + seg, ly + lh - 1, gseg, 1, halo_c);
                    }
                    sx += step;
                }
                // 左右 1px 细虚线控制框
                let mut sy = 0;
                while sy < lh {
                    let seg = (lh - sy).min(dash);
                    surface.fill_rect(lx, ly + sy, 1, seg, line_c);
                    surface.fill_rect(lx + lw - 1, ly + sy, 1, seg, line_c);
                    if sy + seg < lh {
                        let gseg = (lh - sy - seg).min(gap);
                        surface.fill_rect(lx, ly + sy + seg, 1, gseg, halo_c);
                        surface.fill_rect(lx + lw - 1, ly + sy + seg, 1, gseg, halo_c);
                    }
                    sy += step;
                }

                // 右侧中点、底部中点与右下角 4px 控制手柄
                let hovered = session.hit_active_text_box(session.cursor);
                let radius = (4.0 * scale).max(3.5);
                let stroke = (1.3 * scale).max(1.2);
                let handles = [
                    (
                        TextBoxHit::ResizeRight,
                        (r.right() - mb.x) as f32,
                        (r.y - mb.y) as f32 + r.height as f32 * 0.5,
                    ),
                    (
                        TextBoxHit::ResizeBottom,
                        (r.x - mb.x) as f32 + r.width as f32 * 0.5,
                        (r.bottom() - mb.y) as f32,
                    ),
                    (
                        TextBoxHit::ResizeCorner,
                        (r.right() - mb.x) as f32,
                        (r.bottom() - mb.y) as f32,
                    ),
                ];
                for (kind, hx, hy) in handles {
                    let fill = if hovered == Some(kind) {
                        th.accent
                    } else {
                        PURE_WHITE
                    };
                    surface.fill_circle(hx, hy, radius, fill);
                    surface.stroke_circle(hx, hy, radius, stroke, th.accent);
                }
            }
            return;
        }
        let poly_pts: Option<&[PhysicalPoint]> = session
            .canvas
            .polyline_draft
            .as_ref()
            .map(|d| d.points.as_slice())
            .or_else(|| session.canvas.active_polyline());
        if let Some(pts) = poly_pts {
            let r = 4.2 * scale;
            let stroke = (1.6 * scale).max(1.4);
            for &pt in pts {
                let lx = (pt.x - mb.x) as f32;
                let ly = (pt.y - mb.y) as f32;
                surface.fill_circle(lx, ly, r, PURE_WHITE);
                surface.stroke_circle(lx, ly, r, stroke, th.accent);
            }
        }
        return;
    };
    if rect.intersect(&mb).is_none() {
        return;
    }

    let handle_sz = (7.2 * scale).round().max(6.0) as i32;
    let half = handle_sz / 2;
    let fill = Rgba::new(0xE8, 0xEC, 0xF3, 0xFF);
    let stroke = (1.3 * scale).max(1.2);
    for handle in ResizeHandle::ALL {
        let hp = handle.position_on(rect);
        let hr = PhysicalRect::new(
            hp.x - mb.x - half,
            hp.y - mb.y - half,
            handle_sz as u32,
            handle_sz as u32,
        );
        surface.fill_rect(hr.x, hr.y, handle_sz, handle_sz, fill);
        surface.stroke_rounded_rect(hr, 1.0, stroke, th.accent);
    }

    if kind == ShapeKind::Rect {
        if let Some(cp) = session.active_shape_corner_handle() {
            let lx = (cp.x - mb.x) as f32;
            let ly = (cp.y - mb.y) as f32;
            let dragging = session.drag == DragMode::AdjustingCornerRadius;
            let hovering = dragging
                || session.hit_active_shape(session.cursor) == Some(ShapeHit::CornerRadius);

            if hovering {
                let right_x = (rect.right() - mb.x) as f32;
                surface.draw_line_aa(lx, ly, right_x, ly, (1.2 * scale).max(1.0), th.accent_soft);
                surface.fill_circle(lx, ly, 8.2 * scale, th.accent_soft);
            }

            let knob_r = 4.8 * scale;
            surface.fill_circle(lx, ly, knob_r, PURE_WHITE);
            surface.stroke_circle(lx, ly, knob_r, (1.6 * scale).max(1.4), th.accent);
            surface.fill_circle(lx, ly, 1.7 * scale, th.accent);

            if dragging {
                let max_r = (rect.width.min(rect.height) / 2).min(200);
                let cur_r = corner_radius.round() as u32;
                let badge = if cur_r >= max_r && max_r > 0 {
                    format!("圆角 {cur_r}px · 最大")
                } else {
                    format!("圆角 {cur_r}px")
                };
                let bw = (measure_text_width(&badge, TextStyle::UiCaption, scale).ceil() as i32
                    + (16.0 * scale).round() as i32)
                    .max((72.0 * scale).round() as i32);
                let bh = (24.0 * scale).round() as i32;
                let bx = (lx.round() as i32 - bw / 2).clamp(8, (mb.width as i32 - bw - 8).max(8));
                let by = (ly.round() as i32 - bh - (12.0 * scale).round() as i32).max(8);
                let br = PhysicalRect::new(bx, by, bw as u32, bh as u32);
                surface.fill_rounded_rect(br, 6.0 * scale, GLASS_BG);
                surface.stroke_rounded_rect(br, 6.0 * scale, 1.0, GLASS_BORDER);
                texts.push(TextRun {
                    x: br.x,
                    y: br.y,
                    width: bw,
                    height: bh,
                    text: badge,
                    style: TextStyle::UiCaption,
                    align: TextAlign::Center,
                    color: TEXT_PRIMARY,
                });
            }
        }
    }
}

pub(crate) fn draw_toolbar_grip(surface: &mut Surface<'_>, cx: f32, cy: f32, scale: f32) {
    let grip = theme::current().toolbar_grip;
    for col in [-1.0f32, 1.0] {
        for row in [-1.0f32, 0.0, 1.0] {
            surface.fill_circle(
                cx + col * 2.2 * scale,
                cy + row * 4.2 * scale,
                1.1 * scale,
                grip,
            );
        }
    }
}
