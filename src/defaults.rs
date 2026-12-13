//! 設定を NSUserDefaults に保存・読み込みする（キーは Swift 版と同じなので設定を引き継げる）

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2_foundation::{NSArray, NSBundle, NSNumber, NSString, NSUserDefaults};

use crate::settings::{Choice, DisplayMode, FontWeight, Rgba, Settings, TextAlign};

fn defaults() -> Retained<NSUserDefaults> {
    NSUserDefaults::standardUserDefaults()
}

fn has(d: &NSUserDefaults, key: &str) -> bool {
    d.objectForKey(&NSString::from_str(key)).is_some()
}

fn double(d: &NSUserDefaults, key: &str) -> Option<f64> {
    has(d, key).then(|| d.doubleForKey(&NSString::from_str(key)))
}

fn boolean(d: &NSUserDefaults, key: &str) -> Option<bool> {
    has(d, key).then(|| d.boolForKey(&NSString::from_str(key)))
}

fn string(d: &NSUserDefaults, key: &str) -> Option<String> {
    d.stringForKey(&NSString::from_str(key))
        .map(|s| s.to_string())
}

fn doubles(d: &NSUserDefaults, key: &str) -> Option<Vec<f64>> {
    let array = d.arrayForKey(&NSString::from_str(key))?;
    array
        .iter()
        .map(|obj| obj.downcast::<NSNumber>().ok().map(|n| n.doubleValue()))
        .collect()
}

fn choice<T: Choice>(d: &NSUserDefaults, key: &str) -> Option<T> {
    string(d, key).and_then(|s| T::from_key(&s))
}

/// 旧名（KeyC4ster）のときのバンドル ID。設定はこのドメインに保存されていた
const LEGACY_DOMAIN: &str = "local.keyc4ster.KeyC4ster";

/// 新しいバンドル ID の設定がまだなければ、旧名のときの設定をコピーする
fn migrate_legacy_domain(d: &NSUserDefaults) {
    let Some(current) = NSBundle::mainBundle().bundleIdentifier() else {
        return;
    };
    if current.to_string() == LEGACY_DOMAIN {
        return;
    }
    if d.persistentDomainForName(&current)
        .is_some_and(|dict| dict.count() > 0)
    {
        return;
    }
    if let Some(old) = d.persistentDomainForName(&NSString::from_str(LEGACY_DOMAIN)) {
        // SAFETY: persistentDomainForName が返した辞書をそのまま渡すので型は正しい
        unsafe { d.setPersistentDomain_forName(&old, &current) };
    }
}

pub fn load() -> Settings {
    let d = defaults();
    migrate_legacy_domain(&d);
    let base = Settings::default();
    Settings {
        font_name: string(&d, "fontName").unwrap_or(base.font_name),
        font_weight: choice::<FontWeight>(&d, "fontWeight").unwrap_or(base.font_weight),
        font_size: double(&d, "fontSize").unwrap_or(base.font_size),
        text_color: doubles(&d, "textColor")
            .and_then(|v| Rgba::from_slice(&v))
            .unwrap_or(base.text_color),
        text_shadow: boolean(&d, "textShadow").unwrap_or(base.text_shadow),
        text_align: choice::<TextAlign>(&d, "textAlign").unwrap_or(base.text_align),
        box_width: double(&d, "boxWidth").unwrap_or(base.box_width),
        box_height: double(&d, "boxHeight").unwrap_or(base.box_height),
        locked: boolean(&d, "locked").unwrap_or(base.locked),
        height_scale: double(&d, "heightScale").unwrap_or(base.height_scale),
        background_color: doubles(&d, "backgroundColor")
            .and_then(|v| Rgba::from_slice(&v))
            .unwrap_or(base.background_color),
        background_opacity: double(&d, "backgroundOpacity").unwrap_or(base.background_opacity),
        origin: doubles(&d, "origin").and_then(|v| match v[..] {
            [x, y] => Some((x, y)),
            _ => None,
        }),
        display_mode: choice::<DisplayMode>(&d, "displayMode").unwrap_or(base.display_mode),
        duration: double(&d, "duration").unwrap_or(base.duration),
        show_held_modifiers: boolean(&d, "showHeldModifiers").unwrap_or(base.show_held_modifiers),
        paused: false,
        show_frame: false,
    }
}

fn set_doubles(d: &NSUserDefaults, key: &str, values: &[f64]) {
    let numbers: Vec<Retained<NSNumber>> = values.iter().map(|v| NSNumber::new_f64(*v)).collect();
    let array = NSArray::from_retained_slice(&numbers);
    let obj: &AnyObject = &array;
    unsafe { d.setObject_forKey(Some(obj), &NSString::from_str(key)) };
}

fn set_string(d: &NSUserDefaults, key: &str, value: &str) {
    let s = NSString::from_str(value);
    let obj: &AnyObject = &s;
    unsafe { d.setObject_forKey(Some(obj), &NSString::from_str(key)) };
}

pub fn save(s: &Settings) {
    let d = defaults();
    set_string(&d, "fontName", &s.font_name);
    set_string(&d, "fontWeight", s.font_weight.key());
    d.setDouble_forKey(s.font_size, &NSString::from_str("fontSize"));
    set_doubles(&d, "textColor", &s.text_color.to_array());
    d.setBool_forKey(s.text_shadow, &NSString::from_str("textShadow"));
    set_string(&d, "textAlign", s.text_align.key());
    d.setDouble_forKey(s.box_width, &NSString::from_str("boxWidth"));
    d.setDouble_forKey(s.box_height, &NSString::from_str("boxHeight"));
    d.setBool_forKey(s.locked, &NSString::from_str("locked"));
    d.setDouble_forKey(s.height_scale, &NSString::from_str("heightScale"));
    set_doubles(&d, "backgroundColor", &s.background_color.to_array());
    d.setDouble_forKey(
        s.background_opacity,
        &NSString::from_str("backgroundOpacity"),
    );
    match s.origin {
        Some((x, y)) => set_doubles(&d, "origin", &[x, y]),
        None => d.removeObjectForKey(&NSString::from_str("origin")),
    }
    set_string(&d, "displayMode", s.display_mode.key());
    d.setDouble_forKey(s.duration, &NSString::from_str("duration"));
    d.setBool_forKey(
        s.show_held_modifiers,
        &NSString::from_str("showHeldModifiers"),
    );
}
