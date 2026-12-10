import SwiftUI

struct KeyEntry: Identifiable, Equatable {
    let id = UUID()
    var text: String
    var isCombo: Bool
    var updatedAt: Date
}

/// 画面に表示するキー入力の履歴
final class OverlayModel: ObservableObject {
    @Published private(set) var entries: [KeyEntry] = []
    @Published private(set) var heldModifiers: String = ""

    /// マウスがボックスの上にある間は消さない（ドラッグできるように）
    @Published var isHovering = false {
        didSet {
            if !isHovering { touchAll() }
        }
    }

    private let settings: Settings
    private var timer: Timer?
    private let maxTextLength = 120
    /// 連続入力を 1 つのボックスにまとめる間隔
    private let mergeInterval: TimeInterval = 1.2

    init(settings: Settings) {
        self.settings = settings
        timer = Timer.scheduledTimer(withTimeInterval: 0.1, repeats: true) { [weak self] _ in
            self?.removeExpired()
        }
    }

    func push(_ text: String, isCombo: Bool) {
        let now = Date()
        withAnimation(.easeOut(duration: 0.15)) {
            if !isCombo, var last = entries.last, !last.isCombo,
               now.timeIntervalSince(last.updatedAt) < mergeInterval {
                last.text += text
                if last.text.count > maxTextLength {
                    last.text = String(last.text.suffix(maxTextLength))
                }
                last.updatedAt = now
                entries[entries.count - 1] = last
            } else {
                entries.append(KeyEntry(text: text, isCombo: isCombo, updatedAt: now))
                if entries.count > Settings.maxEntries {
                    entries.removeFirst(entries.count - Settings.maxEntries)
                }
            }
        }
    }

    /// キーリピート中は表示を延長する
    func touchLast() {
        guard !entries.isEmpty else { return }
        entries[entries.count - 1].updatedAt = Date()
    }

    func setHeldModifiers(_ symbols: String) {
        guard symbols != heldModifiers else { return }
        withAnimation(.easeOut(duration: 0.1)) { heldModifiers = symbols }
    }

    func clear() {
        entries.removeAll()
        heldModifiers = ""
    }

    private func touchAll() {
        let now = Date()
        for i in entries.indices { entries[i].updatedAt = now }
    }

    private func removeExpired() {
        guard !isHovering else { return }
        let now = Date()
        let duration = settings.duration
        guard entries.contains(where: { now.timeIntervalSince($0.updatedAt) > duration }) else { return }
        withAnimation(.easeOut(duration: 0.35)) {
            entries.removeAll { now.timeIntervalSince($0.updatedAt) > duration }
        }
    }
}
