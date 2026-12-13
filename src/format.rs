//! キーコードと修飾キーを表示用の文字列にする（AppKit に依存しない部分）

pub const FLAG_SHIFT: u64 = 0x0002_0000;
pub const FLAG_CONTROL: u64 = 0x0004_0000;
pub const FLAG_ALTERNATE: u64 = 0x0008_0000;
pub const FLAG_COMMAND: u64 = 0x0010_0000;

/// 文字として表示しにくいキーの記号
pub fn special_key(key_code: i64) -> Option<&'static str> {
    Some(match key_code {
        36 => "↩",
        76 => "⌤",
        48 => "⇥",
        49 => "␣",
        51 => "⌫",
        117 => "⌦",
        53 => "⎋",
        123 => "←",
        124 => "→",
        125 => "↓",
        126 => "↑",
        115 => "↖",
        119 => "↘",
        116 => "⇞",
        121 => "⇟",
        114 => "Help",
        71 => "⌧",
        102 => "英数",
        104 => "かな",
        122 => "F1",
        120 => "F2",
        99 => "F3",
        118 => "F4",
        96 => "F5",
        97 => "F6",
        98 => "F7",
        100 => "F8",
        101 => "F9",
        109 => "F10",
        103 => "F11",
        111 => "F12",
        105 => "F13",
        107 => "F14",
        113 => "F15",
        106 => "F16",
        64 => "F17",
        79 => "F18",
        80 => "F19",
        90 => "F20",
        _ => return None,
    })
}

/// Apple 標準順 (⌃⌥⇧⌘) の修飾キー記号
pub fn modifier_symbols(flags: u64) -> String {
    let mut s = String::new();
    if flags & FLAG_CONTROL != 0 {
        s.push('⌃');
    }
    if flags & FLAG_ALTERNATE != 0 {
        s.push('⌥');
    }
    if flags & FLAG_SHIFT != 0 {
        s.push('⇧');
    }
    if flags & FLAG_COMMAND != 0 {
        s.push('⌘');
    }
    s
}

pub fn has_command_like_modifier(flags: u64) -> bool {
    flags & (FLAG_CONTROL | FLAG_ALTERNATE | FLAG_COMMAND) != 0
}

/// 押されたキーの表示用文字列（修飾キーを除く）。
/// `chars` は Shift のみ反映した文字（NSEvent の charactersIgnoringModifiers）
pub fn key_label(key_code: i64, chars: Option<&str>) -> String {
    if let Some(special) = special_key(key_code) {
        return special.to_string();
    }
    match chars {
        Some(c) if c.chars().next().is_some_and(|ch| !ch.is_control()) => c.to_string(),
        _ => format!("<{key_code}>"),
    }
}

/// 1 回のキー入力をどう表示するか。`None` は表示しない
#[derive(Debug, PartialEq, Eq)]
pub struct Push {
    pub text: String,
    pub is_combo: bool,
}

pub fn classify(
    key_code: i64,
    flags: u64,
    chars: Option<&str>,
    show_all_keys: bool,
) -> Option<Push> {
    let label = key_label(key_code, chars);
    let is_special = special_key(key_code).is_some();

    if has_command_like_modifier(flags) {
        // ⌘⇧K のようなショートカット。文字キーは大文字で表示（Shift は記号で表す）
        let key = if is_special {
            label
        } else {
            label.to_uppercase()
        };
        Some(Push {
            text: modifier_symbols(flags) + &key,
            is_combo: true,
        })
    } else if is_special && flags & FLAG_SHIFT != 0 {
        Some(Push {
            text: format!("⇧{label}"),
            is_combo: true,
        })
    } else if show_all_keys {
        Some(Push {
            text: label,
            is_combo: false,
        })
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn modifiers_in_apple_order() {
        let all = FLAG_COMMAND | FLAG_SHIFT | FLAG_ALTERNATE | FLAG_CONTROL;
        assert_eq!(modifier_symbols(all), "⌃⌥⇧⌘");
        assert_eq!(modifier_symbols(0), "");
    }

    #[test]
    fn shortcut_is_uppercased_combo() {
        let p = classify(40, FLAG_COMMAND | FLAG_SHIFT, Some("K"), true).unwrap();
        assert_eq!(
            p,
            Push {
                text: "⇧⌘K".into(),
                is_combo: true
            }
        );
        let p = classify(40, FLAG_COMMAND, Some("k"), false).unwrap();
        assert_eq!(p.text, "⌘K");
    }

    #[test]
    fn special_keys_use_symbols() {
        assert_eq!(
            classify(123, FLAG_CONTROL | FLAG_ALTERNATE, None, true)
                .unwrap()
                .text,
            "⌃⌥←"
        );
        assert_eq!(
            classify(48, FLAG_SHIFT, None, true).unwrap(),
            Push {
                text: "⇧⇥".into(),
                is_combo: true
            }
        );
        assert_eq!(
            classify(36, 0, Some("\r"), true).unwrap(),
            Push {
                text: "↩".into(),
                is_combo: false
            }
        );
        assert_eq!(classify(102, 0, None, true).unwrap().text, "英数");
    }

    #[test]
    fn plain_typing_depends_on_mode() {
        assert_eq!(
            classify(0, 0, Some("a"), true).unwrap(),
            Push {
                text: "a".into(),
                is_combo: false
            }
        );
        assert_eq!(classify(0, FLAG_SHIFT, Some("A"), true).unwrap().text, "A");
        assert_eq!(classify(0, 0, Some("a"), false), None);
    }

    #[test]
    fn control_characters_fall_back_to_keycode() {
        assert_eq!(key_label(200, Some("\u{10}")), "<200>");
        assert_eq!(key_label(200, None), "<200>");
    }
}
