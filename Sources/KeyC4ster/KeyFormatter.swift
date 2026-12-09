import AppKit
import CoreGraphics

enum KeyFormatter {
    /// 文字として表示しにくいキーの記号
    static let specialKeys: [Int64: String] = [
        36: "↩", 76: "⌤", 48: "⇥", 49: "␣", 51: "⌫", 117: "⌦", 53: "⎋",
        123: "←", 124: "→", 125: "↓", 126: "↑",
        115: "↖", 119: "↘", 116: "⇞", 121: "⇟", 114: "Help", 71: "⌧",
        102: "英数", 104: "かな",
        122: "F1", 120: "F2", 99: "F3", 118: "F4", 96: "F5", 97: "F6",
        98: "F7", 100: "F8", 101: "F9", 109: "F10", 103: "F11", 111: "F12",
        105: "F13", 107: "F14", 113: "F15", 106: "F16", 64: "F17", 79: "F18",
        80: "F19", 90: "F20",
    ]

    /// Apple 標準順 (⌃⌥⇧⌘) の修飾キー記号
    static func modifierSymbols(_ flags: CGEventFlags, includeShift: Bool = true) -> String {
        var s = ""
        if flags.contains(.maskControl) { s += "⌃" }
        if flags.contains(.maskAlternate) { s += "⌥" }
        if includeShift && flags.contains(.maskShift) { s += "⇧" }
        if flags.contains(.maskCommand) { s += "⌘" }
        return s
    }

    static func hasCommandLikeModifier(_ flags: CGEventFlags) -> Bool {
        flags.contains(.maskControl) || flags.contains(.maskAlternate) || flags.contains(.maskCommand)
    }

    /// 押されたキーの表示用文字列（修飾キーを除く）
    static func keyLabel(keyCode: Int64, event: CGEvent) -> String {
        if let special = specialKeys[keyCode] { return special }
        // charactersIgnoringModifiers は Shift のみ反映される（a → A, 1 → !）
        if let chars = NSEvent(cgEvent: event)?.charactersIgnoringModifiers,
           let scalar = chars.unicodeScalars.first,
           !CharacterSet.controlCharacters.contains(scalar) {
            return chars
        }
        return "<\(keyCode)>"
    }
}
