//! オーバーレイとプレビューの描画（AppKit の drawRect: から呼ぶ）

use std::time::Instant;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{AnyThread, MainThreadMarker};
use objc2_app_kit::{
    NSBezierPath, NSColor, NSFont, NSFontAttributeName, NSFontDescriptorSystemDesignRounded,
    NSFontManager, NSFontTraitMask, NSForegroundColorAttributeName, NSGradient, NSGraphicsContext,
    NSImage, NSImageSymbolConfiguration, NSShadow, NSShadowAttributeName, NSStringDrawing,
};
use objc2_core_graphics::CGContext;
use objc2_foundation::{NSArray, NSDictionary, NSPoint, NSRect, NSSize, NSString};

use crate::model::Model;
use crate::settings::{
    self, BOX_PADDING, MONO_FONT, ROUNDED_FONT, ROW_SPACING, Rgba, SYSTEM_FONT, Settings, TextAlign,
};

type Attributes = NSDictionary<NSString, AnyObject>;

fn color(c: Rgba, opacity: f64) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(c.r, c.g, c.b, c.a * opacity)
}

fn white(alpha: f64) -> Retained<NSColor> {
    NSColor::colorWithWhite_alpha(1.0, alpha)
}

fn black(alpha: f64) -> Retained<NSColor> {
    NSColor::colorWithWhite_alpha(0.0, alpha)
}

pub fn font(s: &Settings, size: f64) -> Retained<NSFont> {
    let weight = s.font_weight.ns_weight();
    match s.font_name.as_str() {
        ROUNDED_FONT => {
            let base = NSFont::systemFontOfSize_weight(size, weight);
            base.fontDescriptor()
                .fontDescriptorWithDesign(unsafe { NSFontDescriptorSystemDesignRounded })
                .and_then(|d| NSFont::fontWithDescriptor_size(&d, size))
                .unwrap_or(base)
        }
        SYSTEM_FONT => NSFont::systemFontOfSize_weight(size, weight),
        MONO_FONT => NSFont::monospacedSystemFontOfSize_weight(size, weight),
        family => MainThreadMarker::new()
            .and_then(|mtm| {
                NSFontManager::sharedFontManager(mtm).fontWithFamily_traits_weight_size(
                    &NSString::from_str(family),
                    NSFontTraitMask(0),
                    s.font_weight.manager_weight(),
                    size,
                )
            })
            .unwrap_or_else(|| NSFont::systemFontOfSize_weight(size, weight)),
    }
}

fn attributes(font: &NSFont, color: &NSColor, shadow: Option<&NSShadow>) -> Retained<Attributes> {
    let mut keys: Vec<&NSString> =
        unsafe { vec![NSFontAttributeName, NSForegroundColorAttributeName] };
    let mut values: Vec<&AnyObject> = vec![font.as_ref(), color.as_ref()];
    if let Some(shadow) = shadow {
        keys.push(unsafe { NSShadowAttributeName });
        values.push(shadow.as_ref());
    }
    NSDictionary::from_slices(&keys, &values)
}

fn text_shadow(alpha: f64) -> Retained<NSShadow> {
    let shadow = NSShadow::new();
    shadow.setShadowColor(Some(&black(0.85 * alpha)));
    shadow.setShadowBlurRadius(2.5);
    shadow.setShadowOffset(NSSize::new(0.0, -1.0));
    shadow
}

fn text_size(text: &str, attrs: &Attributes) -> NSSize {
    unsafe { NSString::from_str(text).sizeWithAttributes(Some(attrs)) }
}

/// 幅に収まらない文字列は先頭を省略して最新の入力を見せる
fn truncate_head(text: &str, attrs: &Attributes, max_width: f64) -> String {
    if text_size(text, attrs).width <= max_width {
        return text.to_string();
    }
    let chars: Vec<char> = text.chars().collect();
    // 末尾から何文字残せるかを二分探索
    let (mut lo, mut hi) = (0usize, chars.len());
    while lo < hi {
        let mid = (lo + hi).div_ceil(2);
        let candidate: String = std::iter::once('…')
            .chain(chars[chars.len() - mid..].iter().copied())
            .collect();
        if text_size(&candidate, attrs).width <= max_width {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    std::iter::once('…')
        .chain(chars[chars.len() - lo..].iter().copied())
        .collect()
}

fn draw_text(text: &str, point: NSPoint, attrs: &Attributes) {
    unsafe { NSString::from_str(text).drawAtPoint_withAttributes(point, Some(attrs)) };
}

fn cg_context() -> Option<Retained<CGContext>> {
    NSGraphicsContext::currentContext().map(|c| c.CGContext())
}

/// 不透明度と拡大率（rect の中心基準）をかけて描く
fn with_effect(rect: NSRect, alpha: f64, scale: f64, draw: impl FnOnce()) {
    let Some(ctx) = cg_context() else {
        draw();
        return;
    };
    let ctx = Some(&*ctx);
    CGContext::save_g_state(ctx);
    CGContext::set_alpha(ctx, alpha);
    if scale != 1.0 {
        let (cx, cy) = (
            rect.origin.x + rect.size.width / 2.0,
            rect.origin.y + rect.size.height / 2.0,
        );
        CGContext::translate_ctm(ctx, cx, cy);
        CGContext::scale_ctm(ctx, scale, scale);
        CGContext::translate_ctm(ctx, -cx, -cy);
    }
    draw();
    CGContext::restore_g_state(ctx);
}

pub fn bubble_height(s: &Settings, size: f64) -> f64 {
    size * 1.3 + size * s.height_scale * 2.0
}

/// キーのボックスを 1 つ描く。`width` が None なら文字の幅に合わせ、`x_area` の中で文字揃えに従って置く
pub fn bubble(
    s: &Settings,
    text: &str,
    size: f64,
    emphasized: bool,
    x_area: (f64, f64),
    y: f64,
    width: Option<f64>,
) -> NSRect {
    let font = font(s, size);
    let shadow = s.text_shadow.then(|| text_shadow(1.0));
    let attrs = attributes(&font, &color(s.text_color, 1.0), shadow.as_deref());
    let h_pad = size * 0.6;
    let height = bubble_height(s, size);

    let (area_x, area_w) = x_area;
    let width = match width {
        Some(w) => w.max(1.0),
        None => (text_size(text, &attrs).width + h_pad * 2.0)
            .ceil()
            .min(area_w),
    };
    let x = match s.text_align {
        TextAlign::Leading => area_x,
        TextAlign::Center => area_x + (area_w - width) / 2.0,
        TextAlign::Trailing => area_x + area_w - width,
    };
    let rect = NSRect::new(NSPoint::new(x, y), NSSize::new(width, height));
    let radius = size * 0.45;

    if s.background_opacity > 0.01 {
        let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(rect, radius, radius);
        color(s.background_color, s.background_opacity).setFill();
        path.fill();
        let inset = NSRect::new(
            NSPoint::new(rect.origin.x + 0.5, rect.origin.y + 0.5),
            NSSize::new(rect.size.width - 1.0, rect.size.height - 1.0),
        );
        let border = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(
            inset,
            radius - 0.5,
            radius - 0.5,
        );
        white(if emphasized { 0.3 } else { 0.12 }).setStroke();
        border.setLineWidth(1.0);
        border.stroke();
    }

    let shown = truncate_head(text, &attrs, (width - h_pad * 2.0).max(0.0));
    let text_w = text_size(&shown, &attrs);
    let tx = match s.text_align {
        TextAlign::Leading => rect.origin.x + h_pad,
        TextAlign::Center => rect.origin.x + (width - text_w.width) / 2.0,
        TextAlign::Trailing => rect.origin.x + width - h_pad - text_w.width,
    };
    let ty = rect.origin.y + (height - text_w.height) / 2.0;
    draw_text(&shown, NSPoint::new(tx, ty), &attrs);
    rect
}

/// マウスを乗せたときの枠とヒント
fn box_frame(bounds: NSRect, empty: bool) {
    let path = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(bounds, 12.0, 12.0);
    black(0.12).setFill();
    path.fill();

    let inset = NSRect::new(
        NSPoint::new(bounds.origin.x + 1.0, bounds.origin.y + 1.0),
        NSSize::new(bounds.size.width - 2.0, bounds.size.height - 2.0),
    );
    let dashed = NSBezierPath::bezierPathWithRoundedRect_xRadius_yRadius(inset, 11.0, 11.0);
    dashed.setLineWidth(2.0);
    let dash = [8.0f64, 5.0];
    unsafe { dashed.setLineDash_count_phase(dash.as_ptr(), dash.len() as _, 0.0) };
    white(0.8).setStroke();
    dashed.stroke();

    if empty {
        let font = NSFont::systemFontOfSize_weight(13.0, 0.23);
        let shadow = NSShadow::new();
        shadow.setShadowColor(Some(&black(0.8)));
        shadow.setShadowBlurRadius(2.0);
        let attrs = attributes(&font, &white(1.0), Some(&shadow));
        let hint = "ドラッグで移動・端をドラッグでサイズ変更";
        let size = text_size(hint, &attrs);
        draw_text(
            hint,
            NSPoint::new(
                bounds.origin.x + (bounds.size.width - size.width) / 2.0,
                bounds.origin.y + (bounds.size.height - size.height) / 2.0,
            ),
            &attrs,
        );
    }

    // 右下のサイズ変更マーク
    let d = 24.0;
    let circle = NSRect::new(
        NSPoint::new(
            bounds.origin.x + bounds.size.width - d - 4.0,
            bounds.origin.y + 4.0,
        ),
        NSSize::new(d, d),
    );
    black(0.5).setFill();
    NSBezierPath::bezierPathWithOvalInRect(circle).fill();
    if let Some(image) = symbol("arrow.up.left.and.arrow.down.right", 11.0) {
        let s = image.size();
        image.drawInRect(NSRect::new(
            NSPoint::new(
                circle.origin.x + (d - s.width) / 2.0,
                circle.origin.y + (d - s.height) / 2.0,
            ),
            s,
        ));
    }
}

/// 白く塗った SF Symbols の画像
fn symbol(name: &str, point_size: f64) -> Option<Retained<NSImage>> {
    let image = NSImage::imageWithSystemSymbolName_accessibilityDescription(
        &NSString::from_str(name),
        None,
    )?;
    let size_config =
        NSImageSymbolConfiguration::configurationWithPointSize_weight(point_size, 0.4);
    let colors = NSArray::from_retained_slice(&[white(1.0)]);
    let config = size_config.configurationByApplyingConfiguration(
        &NSImageSymbolConfiguration::configurationWithPaletteColors(&colors),
    );
    image.imageWithSymbolConfiguration(&config)
}

/// オーバーレイ全体を描く
pub fn overlay(bounds: NSRect, s: &Settings, model: &Model, now: Instant) {
    let shows_held = s.show_held_modifiers && !model.held_modifiers.is_empty();
    let shows_frame = s.show_frame || (model.hovering && !s.locked);
    // ボックスに収まる分だけ、新しいものを表示する
    let rows = s.visible_rows().saturating_sub(usize::from(shows_held));
    let shown = &model.entries[model.entries.len().saturating_sub(rows)..];

    if shows_frame {
        box_frame(bounds, shown.is_empty() && !shows_held);
    }

    let area = (
        bounds.origin.x + BOX_PADDING,
        bounds.size.width - BOX_PADDING * 2.0,
    );
    let mut y = bounds.origin.y + BOX_PADDING;

    if shows_held {
        let size = s.font_size * 0.75;
        let h = bubble_height(s, size);
        let rect = NSRect::new(NSPoint::new(area.0, y), NSSize::new(area.1, h));
        with_effect(rect, 0.8, 1.0, || {
            bubble(s, &model.held_modifiers, size, false, area, y, None);
        });
        y += h + ROW_SPACING;
    }

    let row_height = s.bubble_height();
    for entry in shown.iter().rev() {
        let (alpha, scale) = entry.appearance(now);
        let rect = NSRect::new(NSPoint::new(area.0, y), NSSize::new(area.1, row_height));
        with_effect(rect, alpha, scale, || {
            bubble(
                s,
                &entry.text,
                s.font_size,
                entry.is_combo,
                area,
                y,
                Some(area.1),
            );
        });
        y += row_height + ROW_SPACING;
    }
}

/// 設定ウインドウ上部のプレビュー（透過がわかるように模様の上に描く）
pub fn preview(bounds: NSRect, s: &Settings) {
    backdrop(bounds);
    preview_watermark(bounds);
    let h = bubble_height(s, s.font_size);
    let area = (bounds.origin.x + 16.0, bounds.size.width - 32.0);
    let y = bounds.origin.y + (bounds.size.height - h) / 2.0;
    let centered = Settings {
        text_align: settings::TextAlign::Center,
        ..s.clone()
    };
    bubble(&centered, "⌘⇧K  hello", s.font_size, true, area, y, None);
}

/// 色の付いた背景（プレビューやスナップショット用）
pub fn backdrop(bounds: NSRect) {
    let colors = NSArray::from_retained_slice(&[
        NSColor::systemOrangeColor(),
        NSColor::systemPinkColor(),
        NSColor::systemPurpleColor(),
        NSColor::systemBlueColor(),
    ]);
    if let Some(gradient) = NSGradient::initWithColors(NSGradient::alloc(), &colors) {
        gradient.drawInRect_angle(bounds, -35.0);
    }
}

fn preview_watermark(bounds: NSRect) {
    if let Some(ctx) = cg_context() {
        let ctx = Some(&*ctx);
        CGContext::save_g_state(ctx);
        let (cx, cy) = (bounds.size.width / 2.0, bounds.size.height / 2.0);
        CGContext::translate_ctm(ctx, cx, cy);
        CGContext::rotate_ctm(ctx, 8f64.to_radians());
        let font = NSFont::systemFontOfSize_weight(40.0, 0.62);
        let attrs = attributes(&font, &white(0.35), None);
        let text = "Preview  プレビュー  Preview";
        let size = text_size(text, &attrs);
        draw_text(
            text,
            NSPoint::new(-size.width / 2.0, -size.height / 2.0),
            &attrs,
        );
        CGContext::restore_g_state(ctx);
    }
}
