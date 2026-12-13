//! 画面に表示するキー入力の履歴（AppKit に依存しない部分）

use std::time::{Duration, Instant};

/// 連続入力を 1 つのボックスにまとめる間隔
const MERGE_INTERVAL: Duration = Duration::from_millis(1200);
const MAX_TEXT_CHARS: usize = 120;
pub const MAX_ENTRIES: usize = 8;
pub const APPEAR: Duration = Duration::from_millis(150);
pub const DISAPPEAR: Duration = Duration::from_millis(350);

#[derive(Debug, Clone)]
pub struct Entry {
    pub text: String,
    pub is_combo: bool,
    pub appeared_at: Instant,
    pub updated_at: Instant,
    /// 消えるアニメーション中ならその開始時刻
    pub removing_since: Option<Instant>,
}

impl Entry {
    fn is_live(&self) -> bool {
        self.removing_since.is_none()
    }

    /// 表示の不透明度と拡大率（出現は 0.9→1 に拡大しながらフェードイン、消えるときはフェードアウト）
    pub fn appearance(&self, now: Instant) -> (f64, f64) {
        if let Some(since) = self.removing_since {
            let t = progress(now, since, DISAPPEAR);
            return (1.0 - ease_out(t), 1.0);
        }
        let t = ease_out(progress(now, self.appeared_at, APPEAR));
        (t, 0.9 + 0.1 * t)
    }
}

fn progress(now: Instant, since: Instant, total: Duration) -> f64 {
    (now.saturating_duration_since(since).as_secs_f64() / total.as_secs_f64()).clamp(0.0, 1.0)
}

fn ease_out(t: f64) -> f64 {
    1.0 - (1.0 - t).powi(3)
}

#[derive(Debug, Default, Clone)]
pub struct Model {
    pub entries: Vec<Entry>,
    pub held_modifiers: String,
    /// マウスがボックスの上にある間は消さない（ドラッグできるように）
    pub hovering: bool,
}

impl Model {
    pub fn push(&mut self, text: &str, is_combo: bool, now: Instant) {
        if !is_combo
            && let Some(last) = self.entries.last_mut()
            && last.is_live()
            && !last.is_combo
            && now.saturating_duration_since(last.updated_at) < MERGE_INTERVAL
        {
            last.text.push_str(text);
            let count = last.text.chars().count();
            if count > MAX_TEXT_CHARS {
                last.text = last.text.chars().skip(count - MAX_TEXT_CHARS).collect();
            }
            last.updated_at = now;
            return;
        }
        self.entries.push(Entry {
            text: text.to_string(),
            is_combo,
            appeared_at: now,
            updated_at: now,
            removing_since: None,
        });
        let live = self.entries.iter().filter(|e| e.is_live()).count();
        if live > MAX_ENTRIES {
            let mut excess = live - MAX_ENTRIES;
            self.entries.retain(|e| {
                if excess > 0 && e.is_live() {
                    excess -= 1;
                    false
                } else {
                    true
                }
            });
        }
    }

    /// キーリピート中は表示を延長する
    pub fn touch_last(&mut self, now: Instant) {
        if let Some(last) = self.entries.last_mut()
            && last.is_live()
        {
            last.updated_at = now;
        }
    }

    pub fn set_held_modifiers(&mut self, symbols: String) -> bool {
        if symbols == self.held_modifiers {
            return false;
        }
        self.held_modifiers = symbols;
        true
    }

    pub fn set_hovering(&mut self, hovering: bool, now: Instant) {
        self.hovering = hovering;
        if !hovering {
            for e in self.entries.iter_mut().filter(|e| e.is_live()) {
                e.updated_at = now;
            }
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.held_modifiers.clear();
    }

    /// 期限切れの項目を消し始め、消え終わった項目を取り除く。表示が変わったら true
    pub fn tick(&mut self, now: Instant, duration: Duration) -> bool {
        let mut changed = false;
        if !self.hovering {
            for e in self.entries.iter_mut().filter(|e| e.is_live()) {
                if now.saturating_duration_since(e.updated_at) > duration {
                    e.removing_since = Some(now);
                    changed = true;
                }
            }
        }
        let before = self.entries.len();
        self.entries.retain(|e| {
            e.removing_since
                .is_none_or(|s| now.saturating_duration_since(s) < DISAPPEAR)
        });
        changed || before != self.entries.len()
    }

    /// 出現・消去のアニメーション中か
    pub fn is_animating(&self, now: Instant) -> bool {
        self.entries.iter().any(|e| {
            e.removing_since.is_some() || now.saturating_duration_since(e.appeared_at) < APPEAR
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ms(n: u64) -> Duration {
        Duration::from_millis(n)
    }

    #[test]
    fn typing_merges_into_one_entry() {
        let t = Instant::now();
        let mut m = Model::default();
        m.push("h", false, t);
        m.push("i", false, t + ms(500));
        assert_eq!(m.entries.len(), 1);
        assert_eq!(m.entries[0].text, "hi");
        m.push("!", false, t + ms(500) + MERGE_INTERVAL + ms(1));
        assert_eq!(m.entries.len(), 2);
    }

    #[test]
    fn combos_never_merge() {
        let t = Instant::now();
        let mut m = Model::default();
        m.push("⌘K", true, t);
        m.push("a", false, t);
        m.push("⌘S", true, t);
        assert_eq!(m.entries.len(), 3);
    }

    #[test]
    fn long_text_keeps_the_latest_chars() {
        let t = Instant::now();
        let mut m = Model::default();
        for i in 0..130 {
            m.push(if i < 10 { "x" } else { "あ" }, false, t);
        }
        assert_eq!(m.entries[0].text.chars().count(), MAX_TEXT_CHARS);
        assert!(m.entries[0].text.chars().all(|c| c == 'あ'));
    }

    #[test]
    fn keeps_at_most_max_entries() {
        let t = Instant::now();
        let mut m = Model::default();
        for i in 0..12 {
            m.push(&format!("⌘{i}"), true, t);
        }
        assert_eq!(m.entries.len(), MAX_ENTRIES);
        assert_eq!(m.entries[0].text, "⌘4");
    }

    #[test]
    fn expired_entries_fade_then_disappear() {
        let t = Instant::now();
        let mut m = Model::default();
        m.push("⌘K", true, t);
        assert!(!m.tick(t + ms(1000), ms(2000)));
        assert!(m.tick(t + ms(2100), ms(2000)));
        assert_eq!(m.entries.len(), 1);
        assert!(m.entries[0].removing_since.is_some());
        assert!(m.tick(t + ms(2100) + DISAPPEAR, ms(2000)));
        assert!(m.entries.is_empty());
    }

    #[test]
    fn hovering_keeps_entries() {
        let t = Instant::now();
        let mut m = Model::default();
        m.push("⌘K", true, t);
        m.set_hovering(true, t);
        m.tick(t + ms(5000), ms(2000));
        assert!(m.entries[0].removing_since.is_none());
        // 離れたらそこから表示時間を数え直す
        m.set_hovering(false, t + ms(5000));
        m.tick(t + ms(6000), ms(2000));
        assert!(m.entries[0].removing_since.is_none());
    }

    #[test]
    fn appearance_animates_in() {
        let t = Instant::now();
        let mut m = Model::default();
        m.push("a", false, t);
        let (a0, s0) = m.entries[0].appearance(t);
        assert_eq!((a0, s0), (0.0, 0.9));
        assert_eq!(m.entries[0].appearance(t + APPEAR), (1.0, 1.0));
        assert!(m.is_animating(t));
        assert!(!m.is_animating(t + APPEAR));
    }
}
