//! 設定ウインドウ（メニューバーの ⌨ › 設定… / ⌘,）

use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Sel};
use objc2::{MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{
    NSBackingStoreType, NSButton, NSColor, NSColorPanel, NSColorSpace, NSColorWell, NSControl,
    NSControlStateValueOff, NSControlStateValueOn, NSFont, NSFontManager, NSMenuItem,
    NSPopUpButton, NSResponder, NSSegmentSwitchTracking, NSSegmentedControl, NSSlider, NSTextField,
    NSView, NSWindow, NSWindowStyleMask,
};
use objc2_foundation::{NSArray, NSObject, NSPoint, NSRect, NSSize, NSString};

use crate::app;
use crate::draw;
use crate::settings::{
    self, Choice, DisplayMode, FontWeight, MAX_BOX_HEIGHT, MAX_BOX_WIDTH, MIN_BOX_WIDTH, Rgba,
    Settings, TextAlign,
};

const WIDTH: f64 = 480.0;
const PREVIEW_HEIGHT: f64 = 150.0;
const MARGIN: f64 = 20.0;
const ROW: f64 = 30.0;
const LABEL_W: f64 = 130.0;
const VALUE_W: f64 = 64.0;

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(isize)]
enum Field {
    Font = 1,
    Weight,
    Size,
    TextColor,
    Shadow,
    Align,
    Width,
    Height,
    RowPadding,
    BackgroundColor,
    BackgroundOpacity,
    Duration,
    Mode,
    HeldModifiers,
    Frame,
    Locked,
}

const FIELDS: [Field; 16] = [
    Field::Font,
    Field::Weight,
    Field::Size,
    Field::TextColor,
    Field::Shadow,
    Field::Align,
    Field::Width,
    Field::Height,
    Field::RowPadding,
    Field::BackgroundColor,
    Field::BackgroundOpacity,
    Field::Duration,
    Field::Mode,
    Field::HeldModifiers,
    Field::Frame,
    Field::Locked,
];

impl Field {
    fn from_tag(tag: isize) -> Option<Self> {
        FIELDS.into_iter().find(|f| *f as isize == tag)
    }
}

struct SliderRow {
    field: Field,
    slider: Retained<NSSlider>,
    value: Retained<NSTextField>,
}

pub struct SettingsUi {
    pub window: Retained<NSWindow>,
    preview: Retained<PreviewView>,
    /// フォントのポップアップの各項目に対応するフォント名（区切り線は None）
    font_names: Vec<Option<String>>,
    font: Retained<NSPopUpButton>,
    weight: Retained<NSPopUpButton>,
    mode: Retained<NSPopUpButton>,
    align: Retained<NSSegmentedControl>,
    text_color: Retained<NSColorWell>,
    background_color: Retained<NSColorWell>,
    checks: Vec<(Field, Retained<NSButton>)>,
    sliders: Vec<SliderRow>,
}

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KCFlippedView"]
    struct FlippedView;

    impl FlippedView {
        #[unsafe(method(isFlipped))]
        fn is_flipped(&self) -> bool {
            true
        }
    }
);

define_class!(
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "KCPreviewView"]
    struct PreviewView;

    impl PreviewView {
        #[unsafe(method(drawRect:))]
        fn draw_rect(&self, _dirty: NSRect) {
            let s = app::settings();
            draw::preview(self.bounds(), &s);
        }
    }
);

fn rect(x: f64, y: f64, w: f64, h: f64) -> NSRect {
    NSRect::new(NSPoint::new(x, y), NSSize::new(w, h))
}

fn label(mtm: MainThreadMarker, text: &str, frame: NSRect) -> Retained<NSTextField> {
    let l = NSTextField::labelWithString(&NSString::from_str(text), mtm);
    l.setFrame(frame);
    l
}

fn slider_text(field: Field, v: f64) -> String {
    match field {
        Field::Size => format!("{} pt", v as i64),
        Field::Width | Field::Height => format!("{} px", v as i64),
        Field::RowPadding | Field::BackgroundOpacity => format!("{}%", (v * 100.0).round() as i64),
        Field::Duration => format!("{v:.1} 秒"),
        _ => String::new(),
    }
}

fn slider_value(field: Field, s: &Settings) -> f64 {
    match field {
        Field::Size => s.font_size,
        Field::Width => s.box_width,
        Field::Height => s.box_height,
        Field::RowPadding => s.height_scale,
        Field::BackgroundOpacity => s.background_opacity,
        Field::Duration => s.duration,
        _ => 0.0,
    }
}

fn check_value(field: Field, s: &Settings) -> bool {
    match field {
        Field::Shadow => s.text_shadow,
        Field::HeldModifiers => s.show_held_modifiers,
        Field::Frame => s.show_frame,
        Field::Locked => s.locked,
        _ => false,
    }
}

fn ns_color(c: Rgba) -> Retained<NSColor> {
    NSColor::colorWithSRGBRed_green_blue_alpha(c.r, c.g, c.b, c.a)
}

fn rgba(color: &NSColor) -> Option<Rgba> {
    let c = color.colorUsingColorSpace(&NSColorSpace::sRGBColorSpace())?;
    Some(Rgba::new(
        c.redComponent(),
        c.greenComponent(),
        c.blueComponent(),
        c.alphaComponent(),
    ))
}

fn round_to(v: f64, step: f64) -> f64 {
    (v / step).round() * step
}

/// 1 行ずつ上から並べるための補助
struct Layout<'a> {
    mtm: MainThreadMarker,
    view: &'a NSView,
    target: &'a AnyObject,
    action: Sel,
    y: f64,
}

impl Layout<'_> {
    fn add(&self, v: &NSView) {
        self.view.addSubview(v);
    }

    fn section(&mut self, title: &str) {
        self.y += 10.0;
        let l = label(
            self.mtm,
            title,
            rect(MARGIN, self.y, WIDTH - MARGIN * 2.0, 20.0),
        );
        l.setFont(Some(&NSFont::boldSystemFontOfSize(13.0)));
        self.add(&l);
        self.y += 24.0;
    }

    fn row_label(&self, title: &str) {
        let l = label(
            self.mtm,
            title,
            rect(MARGIN + 8.0, self.y + 5.0, LABEL_W, 18.0),
        );
        self.add(&l);
    }

    fn connect(&self, control: &NSControl, field: Field) {
        unsafe { control.setTarget(Some(self.target)) };
        unsafe { control.setAction(Some(self.action)) };
        control.setTag(field as isize);
    }

    fn control_frame(&self) -> NSRect {
        let x = MARGIN + 8.0 + LABEL_W;
        rect(x, self.y + 2.0, WIDTH - x - MARGIN, 24.0)
    }

    fn popup(&mut self, title: &str, field: Field, items: &[&str]) -> Retained<NSPopUpButton> {
        self.row_label(title);
        let p = NSPopUpButton::initWithFrame_pullsDown(
            NSPopUpButton::alloc(self.mtm),
            self.control_frame(),
            false,
        );
        for item in items {
            p.addItemWithTitle(&NSString::from_str(item));
        }
        self.connect(&p, field);
        self.add(&p);
        self.y += ROW;
        p
    }

    fn slider(&mut self, title: &str, field: Field, min: f64, max: f64) -> SliderRow {
        self.row_label(title);
        let f = self.control_frame();
        let slider = NSSlider::initWithFrame(
            NSSlider::alloc(self.mtm),
            rect(f.origin.x, f.origin.y, f.size.width - VALUE_W - 8.0, 24.0),
        );
        slider.setMinValue(min);
        slider.setMaxValue(max);
        slider.setContinuous(true);
        self.connect(&slider, field);
        self.add(&slider);
        let value = label(
            self.mtm,
            "",
            rect(WIDTH - MARGIN - VALUE_W, self.y + 5.0, VALUE_W, 18.0),
        );
        value.setAlignment(objc2_app_kit::NSTextAlignment::Right);
        value.setTextColor(Some(&NSColor::secondaryLabelColor()));
        value.setFont(Some(&NSFont::monospacedDigitSystemFontOfSize_weight(
            13.0, 0.0,
        )));
        self.add(&value);
        self.y += ROW;
        SliderRow {
            field,
            slider,
            value,
        }
    }

    fn check(&mut self, title: &str, field: Field) -> (Field, Retained<NSButton>) {
        let b = unsafe {
            NSButton::checkboxWithTitle_target_action(
                &NSString::from_str(title),
                None,
                None,
                self.mtm,
            )
        };
        b.setFrame(rect(
            MARGIN + 8.0,
            self.y + 3.0,
            WIDTH - MARGIN * 2.0 - 8.0,
            22.0,
        ));
        self.connect(&b, field);
        self.add(&b);
        self.y += ROW;
        (field, b)
    }

    fn color(&mut self, title: &str, field: Field) -> Retained<NSColorWell> {
        self.row_label(title);
        let f = self.control_frame();
        let well = NSColorWell::initWithFrame(
            NSColorWell::alloc(self.mtm),
            rect(f.origin.x, f.origin.y, 52.0, 24.0),
        );
        self.connect(&well, field);
        self.add(&well);
        self.y += ROW;
        well
    }

    fn button(&self, title: &str, action: Sel, frame: NSRect) {
        let b = unsafe {
            NSButton::buttonWithTitle_target_action(
                &NSString::from_str(title),
                Some(self.target),
                Some(action),
                self.mtm,
            )
        };
        b.setFrame(frame);
        self.add(&b);
    }
}

pub fn build(mtm: MainThreadMarker, target: &AnyObject) -> SettingsUi {
    let font_titles = vec!["システム（丸ゴシック）", "システム", "システム（等幅）"];
    let mut font_names: Vec<Option<String>> = vec![
        Some(settings::ROUNDED_FONT.into()),
        Some(settings::SYSTEM_FONT.into()),
        Some(settings::MONO_FONT.into()),
    ];
    let families: Vec<String> = NSFontManager::sharedFontManager(mtm)
        .availableFontFamilies()
        .iter()
        .map(|f| f.to_string())
        .collect();

    let content = FlippedView::alloc(mtm).set_ivars(());
    let content: Retained<FlippedView> =
        unsafe { msg_send![super(content), initWithFrame: rect(0.0, 0.0, WIDTH, 800.0)] };

    let preview = PreviewView::alloc(mtm).set_ivars(());
    let preview: Retained<PreviewView> =
        unsafe { msg_send![super(preview), initWithFrame: rect(0.0, 0.0, WIDTH, PREVIEW_HEIGHT)] };
    content.addSubview(&preview);

    let mut l = Layout {
        mtm,
        view: &content,
        target,
        action: sel!(settingChanged:),
        y: PREVIEW_HEIGHT + 4.0,
    };

    l.section("文字");
    let font = l.popup("フォント", Field::Font, &font_titles);
    font.menu()
        .unwrap()
        .addItem(&NSMenuItem::separatorItem(mtm));
    font_names.push(None);
    for family in &families {
        font.addItemWithTitle(&NSString::from_str(family));
        font_names.push(Some(family.clone()));
    }
    let weight_titles: Vec<&str> = FontWeight::ALL.iter().map(|w| w.title()).collect();
    let weight = l.popup("太さ", Field::Weight, &weight_titles);
    let mut sliders = vec![l.slider("サイズ", Field::Size, 14.0, 96.0)];
    let text_color = l.color("文字色", Field::TextColor);
    let mut checks = vec![l.check("文字に影をつける", Field::Shadow)];

    l.row_label("文字揃え");
    let align_labels: Vec<Retained<NSString>> = TextAlign::ALL
        .iter()
        .map(|a| NSString::from_str(a.title()))
        .collect();
    let align = unsafe {
        NSSegmentedControl::segmentedControlWithLabels_trackingMode_target_action(
            &NSArray::from_retained_slice(&align_labels),
            NSSegmentSwitchTracking::SelectOne,
            Some(target),
            Some(sel!(settingChanged:)),
            mtm,
        )
    };
    let f = l.control_frame();
    align.setFrame(rect(f.origin.x, f.origin.y, f.size.width, 24.0));
    align.setTag(Field::Align as isize);
    l.add(&align);
    l.y += ROW;

    l.section("ボックス");
    sliders.push(l.slider("横幅", Field::Width, MIN_BOX_WIDTH, MAX_BOX_WIDTH));
    sliders.push(l.slider("高さ", Field::Height, 60.0, MAX_BOX_HEIGHT));
    sliders.push(l.slider("行の余白", Field::RowPadding, 0.1, 1.2));
    let note = label(
        mtm,
        "画面上のボックスにマウスを乗せると、ドラッグで移動、端や角のドラッグでサイズ変更もできます。",
        rect(MARGIN + 8.0, l.y, WIDTH - MARGIN * 2.0 - 8.0, 32.0),
    );
    note.setFont(Some(&NSFont::systemFontOfSize(11.0)));
    note.setTextColor(Some(&NSColor::secondaryLabelColor()));
    note.setUsesSingleLineMode(false);
    note.setMaximumNumberOfLines(2);
    note.cell().unwrap().setWraps(true);
    l.add(&note);
    l.y += 36.0;
    let background_color = l.color("背景色", Field::BackgroundColor);
    sliders.push(l.slider("背景の不透明度", Field::BackgroundOpacity, 0.0, 1.0));

    l.section("表示");
    sliders.push(l.slider("表示時間", Field::Duration, 0.5, 10.0));
    let mode_titles: Vec<&str> = DisplayMode::ALL.iter().map(|m| m.title()).collect();
    let mode = l.popup("表示するキー", Field::Mode, &mode_titles);
    checks.push(l.check("押している修飾キーを表示", Field::HeldModifiers));
    checks.push(l.check("ボックスの枠を常に表示", Field::Frame));
    checks.push(l.check(
        "位置をロック（ボックスの上もクリックを透過）",
        Field::Locked,
    ));

    l.y += 12.0;
    l.button(
        "画面でテスト表示",
        sel!(testDisplay:),
        rect(MARGIN, l.y, 170.0, 28.0),
    );
    l.button(
        "見た目を初期設定に戻す",
        sel!(resetAppearance:),
        rect(WIDTH - MARGIN - 200.0, l.y, 200.0, 28.0),
    );
    let height = l.y + 28.0 + MARGIN;

    content.setFrame(rect(0.0, 0.0, WIDTH, height));
    let window = unsafe {
        NSWindow::initWithContentRect_styleMask_backing_defer(
            NSWindow::alloc(mtm),
            rect(0.0, 0.0, WIDTH, height),
            NSWindowStyleMask::Titled
                | NSWindowStyleMask::Closable
                | NSWindowStyleMask::Miniaturizable,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    window.setTitle(&NSString::from_str("KeyC4ster 設定"));
    unsafe { window.setReleasedWhenClosed(false) };
    window.setContentView(Some(&content));
    window.center();

    // 文字色は透明度も選べるようにする
    NSColorPanel::sharedColorPanel(mtm).setShowsAlpha(true);

    SettingsUi {
        window,
        preview,
        font_names,
        font,
        weight,
        mode,
        align,
        text_color,
        background_color,
        checks,
        sliders,
    }
}

impl SettingsUi {
    /// 設定値をコントロールに反映する
    pub fn sync(&self, s: &Settings) {
        let font_index = self
            .font_names
            .iter()
            .position(|n| n.as_deref() == Some(s.font_name.as_str()))
            .unwrap_or(0);
        self.font.selectItemAtIndex(font_index as isize);
        self.weight
            .selectItemAtIndex(s.font_weight.index() as isize);
        self.mode.selectItemAtIndex(s.display_mode.index() as isize);
        self.align.setSelectedSegment(s.text_align.index() as isize);
        self.text_color.setColor(&ns_color(s.text_color));
        self.background_color
            .setColor(&ns_color(s.background_color));
        for (field, b) in &self.checks {
            b.setState(if check_value(*field, s) {
                NSControlStateValueOn
            } else {
                NSControlStateValueOff
            });
        }
        for row in &self.sliders {
            if row.field == Field::Height {
                row.slider.setMinValue(s.min_box_height());
            }
            let v = slider_value(row.field, s);
            row.slider.setDoubleValue(v);
            row.value
                .setStringValue(&NSString::from_str(&slider_text(row.field, v)));
        }
        self.preview.setNeedsDisplay(true);
    }

    /// コントロールの操作を設定値に反映する
    pub fn apply(&self, sender: &AnyObject, s: &mut Settings) {
        let Some(control) = sender.downcast_ref::<NSControl>() else {
            return;
        };
        let Some(field) = Field::from_tag(control.tag()) else {
            return;
        };
        let index = |p: &NSPopUpButton| p.indexOfSelectedItem().max(0) as usize;
        match field {
            Field::Font => {
                if let Some(Some(name)) = self.font_names.get(index(&self.font)) {
                    s.font_name = name.clone();
                }
            }
            Field::Weight => {
                s.font_weight = FontWeight::ALL[index(&self.weight).min(FontWeight::ALL.len() - 1)]
            }
            Field::Mode => {
                s.display_mode = DisplayMode::ALL[index(&self.mode).min(DisplayMode::ALL.len() - 1)]
            }
            Field::Align => {
                let i = self.align.selectedSegment().max(0) as usize;
                s.text_align = TextAlign::ALL[i.min(TextAlign::ALL.len() - 1)];
            }
            Field::TextColor => {
                if let Some(c) = rgba(&self.text_color.color()) {
                    s.text_color = c;
                }
            }
            Field::BackgroundColor => {
                if let Some(c) = rgba(&self.background_color.color()) {
                    s.background_color = Rgba { a: 1.0, ..c };
                }
            }
            Field::Shadow | Field::HeldModifiers | Field::Frame | Field::Locked => {
                let on = control
                    .downcast_ref::<NSButton>()
                    .is_some_and(|b| b.state() == NSControlStateValueOn);
                match field {
                    Field::Shadow => s.text_shadow = on,
                    Field::HeldModifiers => s.show_held_modifiers = on,
                    Field::Frame => s.show_frame = on,
                    _ => s.locked = on,
                }
            }
            Field::Size
            | Field::Width
            | Field::Height
            | Field::RowPadding
            | Field::BackgroundOpacity
            | Field::Duration => {
                let v = control.doubleValue();
                match field {
                    Field::Size => s.font_size = v.round(),
                    Field::Width => s.box_width = round_to(v, 10.0),
                    Field::Height => s.box_height = round_to(v, 10.0).max(s.min_box_height()),
                    Field::RowPadding => s.height_scale = v,
                    Field::BackgroundOpacity => s.background_opacity = v,
                    _ => s.duration = round_to(v, 0.5),
                }
            }
        }
    }
}
