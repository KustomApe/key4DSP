//! 設定値とレイアウトの計算（保存は defaults.rs）

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rgba {
    pub r: f64,
    pub g: f64,
    pub b: f64,
    pub a: f64,
}

impl Rgba {
    pub const fn new(r: f64, g: f64, b: f64, a: f64) -> Self {
        Self { r, g, b, a }
    }

    pub fn from_slice(v: &[f64]) -> Option<Self> {
        match v {
            [r, g, b, a] => Some(Self::new(*r, *g, *b, *a)),
            _ => None,
        }
    }

    pub fn to_array(self) -> [f64; 4] {
        [self.r, self.g, self.b, self.a]
    }
}

/// 文字列で保存する選択肢
pub trait Choice: Sized + Copy + PartialEq + 'static {
    const ALL: &'static [Self];
    fn key(self) -> &'static str;
    fn title(self) -> &'static str;

    fn from_key(s: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|c| c.key() == s)
    }

    fn index(self) -> usize {
        Self::ALL.iter().position(|c| *c == self).unwrap_or(0)
    }
}

macro_rules! choice {
    ($name:ident { $($variant:ident = $key:literal, $title:literal;)* }) => {
        #[derive(Debug, Clone, Copy, PartialEq, Eq)]
        pub enum $name { $($variant),* }

        impl Choice for $name {
            const ALL: &'static [Self] = &[$(Self::$variant),*];
            fn key(self) -> &'static str {
                match self { $(Self::$variant => $key),* }
            }
            fn title(self) -> &'static str {
                match self { $(Self::$variant => $title),* }
            }
        }
    };
}

choice!(OverlayPosition {
    BottomLeft = "bottomLeft", "左下";
    BottomCenter = "bottomCenter", "中央下";
    BottomRight = "bottomRight", "右下";
    TopLeft = "topLeft", "左上";
    TopCenter = "topCenter", "中央上";
    TopRight = "topRight", "右上";
});

impl OverlayPosition {
    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopCenter | Self::TopRight)
    }
}

choice!(DisplayMode {
    All = "all", "すべてのキー";
    CombosOnly = "combosOnly", "修飾キー付きのショートカットのみ";
});

choice!(TextAlign {
    Leading = "leading", "左";
    Center = "center", "中央";
    Trailing = "trailing", "右";
});

choice!(FontWeight {
    Regular = "regular", "標準";
    Medium = "medium", "中";
    Semibold = "semibold", "やや太";
    Bold = "bold", "太";
    Heavy = "heavy", "極太";
});

impl FontWeight {
    /// NSFontWeight の値
    pub fn ns_weight(self) -> f64 {
        match self {
            Self::Regular => 0.0,
            Self::Medium => 0.23,
            Self::Semibold => 0.3,
            Self::Bold => 0.4,
            Self::Heavy => 0.56,
        }
    }

    /// NSFontManager の太さ (0〜15)
    pub fn manager_weight(self) -> isize {
        match self {
            Self::Regular => 5,
            Self::Medium => 6,
            Self::Semibold => 8,
            Self::Bold => 9,
            Self::Heavy => 11,
        }
    }
}

/// フォント名の特別な値
pub const ROUNDED_FONT: &str = "";
pub const SYSTEM_FONT: &str = "__system";
pub const MONO_FONT: &str = "__mono";

pub const ROW_SPACING: f64 = 10.0;
pub const BOX_PADDING: f64 = 12.0;
pub const MIN_BOX_WIDTH: f64 = 200.0;
pub const MAX_BOX_WIDTH: f64 = 2400.0;
pub const MAX_BOX_HEIGHT: f64 = 1400.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    // 文字
    pub font_name: String,
    pub font_weight: FontWeight,
    pub font_size: f64,
    pub text_color: Rgba,
    pub text_shadow: bool,
    pub text_align: TextAlign,

    // ボックス
    pub box_width: f64,
    pub box_height: f64,
    /// ロック中はボックスを動かせず、クリックが下のウインドウへ通る
    pub locked: bool,
    /// 1 行の縦の余白（文字サイズに対する比率）
    pub height_scale: f64,
    pub background_color: Rgba,
    pub background_opacity: f64,
    /// ウインドウ左下の位置（ドラッグで保存）
    pub origin: Option<(f64, f64)>,

    // 表示
    pub display_mode: DisplayMode,
    pub duration: f64,
    pub show_held_modifiers: bool,

    // 保存しない状態
    pub paused: bool,
    /// ボックスの枠を常に表示する
    pub show_frame: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            font_name: ROUNDED_FONT.into(),
            font_weight: FontWeight::Semibold,
            font_size: 32.0,
            text_color: Rgba::new(1.0, 1.0, 1.0, 1.0),
            text_shadow: true,
            text_align: TextAlign::Center,
            box_width: 720.0,
            box_height: 300.0,
            locked: false,
            height_scale: 0.55,
            background_color: Rgba::new(0.0, 0.0, 0.0, 1.0),
            background_opacity: 0.35,
            origin: None,
            display_mode: DisplayMode::All,
            duration: 2.0,
            show_held_modifiers: true,
            paused: false,
            show_frame: false,
        }
    }
}

impl Settings {
    /// 見た目だけを初期値に戻す（位置・ロック・表示するキーなどは残す）
    pub fn reset_appearance(&mut self) {
        let d = Settings::default();
        self.font_name = d.font_name;
        self.font_weight = d.font_weight;
        self.font_size = d.font_size;
        self.text_color = d.text_color;
        self.text_shadow = d.text_shadow;
        self.text_align = d.text_align;
        self.box_width = d.box_width;
        self.box_height = d.box_height;
        self.height_scale = d.height_scale;
        self.background_color = d.background_color;
        self.background_opacity = d.background_opacity;
        self.duration = d.duration;
    }

    pub fn bubble_height(&self) -> f64 {
        self.font_size * 1.3 + self.font_size * self.height_scale * 2.0
    }

    pub fn min_box_height(&self) -> f64 {
        self.bubble_height() + BOX_PADDING * 2.0
    }

    /// ボックスに収まる行数
    pub fn visible_rows(&self) -> usize {
        let usable = self.box_height - BOX_PADDING * 2.0 + ROW_SPACING;
        ((usable / (self.bubble_height() + ROW_SPACING)) as usize).max(1)
    }

    /// ウインドウ＝ボックスの大きさ
    pub fn window_size(&self) -> (f64, f64) {
        (self.box_width, self.box_height.max(self.min_box_height()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_box_fits_three_rows() {
        let s = Settings::default();
        // 32 * 1.3 + 32 * 0.55 * 2 = 76.8
        assert!((s.bubble_height() - 76.8).abs() < 1e-9);
        assert_eq!(s.visible_rows(), 3);
        assert_eq!(s.window_size(), (720.0, 300.0));
    }

    #[test]
    fn window_is_never_shorter_than_one_row() {
        let s = Settings {
            box_height: 10.0,
            font_size: 96.0,
            ..Settings::default()
        };
        assert_eq!(s.visible_rows(), 1);
        assert_eq!(s.window_size().1, s.min_box_height());
    }

    #[test]
    fn choices_round_trip() {
        for p in OverlayPosition::ALL {
            assert_eq!(OverlayPosition::from_key(p.key()), Some(*p));
        }
        assert_eq!(
            DisplayMode::from_key("combosOnly"),
            Some(DisplayMode::CombosOnly)
        );
        assert_eq!(FontWeight::from_key("nope"), None);
        assert_eq!(TextAlign::Trailing.index(), 2);
    }

    #[test]
    fn reset_keeps_position_and_mode() {
        let mut s = Settings {
            font_size: 60.0,
            origin: Some((10.0, 20.0)),
            locked: true,
            display_mode: DisplayMode::CombosOnly,
            ..Settings::default()
        };
        s.reset_appearance();
        assert_eq!(s.font_size, 32.0);
        assert_eq!(s.origin, Some((10.0, 20.0)));
        assert!(s.locked);
        assert_eq!(s.display_mode, DisplayMode::CombosOnly);
    }
}
