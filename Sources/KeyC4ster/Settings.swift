import AppKit
import SwiftUI
import Combine

/// sRGB の色（UserDefaults に保存できる形）
struct RGBA: Equatable {
    var r, g, b, a: Double

    init(_ r: Double, _ g: Double, _ b: Double, _ a: Double = 1) {
        self.r = r; self.g = g; self.b = b; self.a = a
    }

    init(color: Color) {
        let ns = NSColor(color).usingColorSpace(.sRGB) ?? .white
        self.init(Double(ns.redComponent), Double(ns.greenComponent), Double(ns.blueComponent), Double(ns.alphaComponent))
    }

    init?(array: [Double]?) {
        guard let array, array.count == 4 else { return nil }
        self.init(array[0], array[1], array[2], array[3])
    }

    var array: [Double] { [r, g, b, a] }
    var color: Color { Color(.sRGB, red: r, green: g, blue: b, opacity: a) }
}

enum OverlayPosition: String, CaseIterable {
    case bottomLeft, bottomCenter, bottomRight, topLeft, topCenter, topRight

    var title: String {
        switch self {
        case .bottomLeft: return "左下"
        case .bottomCenter: return "中央下"
        case .bottomRight: return "右下"
        case .topLeft: return "左上"
        case .topCenter: return "中央上"
        case .topRight: return "右上"
        }
    }

    var isTop: Bool { [.topLeft, .topCenter, .topRight].contains(self) }
}

enum DisplayMode: String, CaseIterable {
    case all, combosOnly

    var title: String {
        switch self {
        case .all: return "すべてのキー"
        case .combosOnly: return "修飾キー付きのショートカットのみ"
        }
    }
}

enum TextAlign: String, CaseIterable {
    case leading, center, trailing

    var title: String {
        switch self {
        case .leading: return "左"
        case .center: return "中央"
        case .trailing: return "右"
        }
    }

    var alignment: Alignment {
        switch self {
        case .leading: return .leading
        case .center: return .center
        case .trailing: return .trailing
        }
    }

    var horizontal: HorizontalAlignment {
        switch self {
        case .leading: return .leading
        case .center: return .center
        case .trailing: return .trailing
        }
    }
}

enum FontWeightOption: String, CaseIterable {
    case regular, medium, semibold, bold, heavy

    var title: String {
        switch self {
        case .regular: return "標準"
        case .medium: return "中"
        case .semibold: return "やや太"
        case .bold: return "太"
        case .heavy: return "極太"
        }
    }

    var weight: Font.Weight {
        switch self {
        case .regular: return .regular
        case .medium: return .medium
        case .semibold: return .semibold
        case .bold: return .bold
        case .heavy: return .heavy
        }
    }
}

final class Settings: ObservableObject {
    static let shared = Settings()
    private let defaults = UserDefaults.standard

    /// フォント名の特別な値
    static let roundedFont = ""
    static let systemFont = "__system"
    static let monoFont = "__mono"

    // 文字
    @Published var fontName: String { didSet { defaults.set(fontName, forKey: "fontName") } }
    @Published var fontWeight: FontWeightOption { didSet { defaults.set(fontWeight.rawValue, forKey: "fontWeight") } }
    @Published var fontSize: Double { didSet { defaults.set(fontSize, forKey: "fontSize") } }
    @Published var textColor: RGBA { didSet { defaults.set(textColor.array, forKey: "textColor") } }
    @Published var textShadow: Bool { didSet { defaults.set(textShadow, forKey: "textShadow") } }
    @Published var textAlign: TextAlign { didSet { defaults.set(textAlign.rawValue, forKey: "textAlign") } }

    // ボックス
    @Published var boxWidth: Double { didSet { defaults.set(boxWidth, forKey: "boxWidth") } }
    @Published var boxHeight: Double { didSet { defaults.set(boxHeight, forKey: "boxHeight") } }
    /// ロック中はボックスを動かせず、クリックが下のウインドウへ通る
    @Published var locked: Bool { didSet { defaults.set(locked, forKey: "locked") } }
    /// 1 行の縦の余白（文字サイズに対する比率）
    @Published var heightScale: Double { didSet { defaults.set(heightScale, forKey: "heightScale") } }
    @Published var backgroundColor: RGBA { didSet { defaults.set(backgroundColor.array, forKey: "backgroundColor") } }
    @Published var backgroundOpacity: Double { didSet { defaults.set(backgroundOpacity, forKey: "backgroundOpacity") } }
    /// ウインドウ左下の位置（ドラッグで保存）
    @Published var origin: CGPoint? {
        didSet { defaults.set(origin.map { [Double($0.x), Double($0.y)] }, forKey: "origin") }
    }

    // 表示
    @Published var displayMode: DisplayMode { didSet { defaults.set(displayMode.rawValue, forKey: "displayMode") } }
    @Published var duration: Double { didSet { defaults.set(duration, forKey: "duration") } }
    @Published var showHeldModifiers: Bool { didSet { defaults.set(showHeldModifiers, forKey: "showHeldModifiers") } }

    // 保存しない状態
    @Published var paused = false
    /// ボックスの枠を常に表示する
    @Published var showFrame = false

    private init() {
        let d = UserDefaults.standard
        fontName = d.string(forKey: "fontName") ?? Settings.roundedFont
        fontWeight = FontWeightOption(rawValue: d.string(forKey: "fontWeight") ?? "") ?? .semibold
        fontSize = d.object(forKey: "fontSize") as? Double ?? 32
        textColor = RGBA(array: d.array(forKey: "textColor") as? [Double]) ?? RGBA(1, 1, 1)
        textShadow = d.object(forKey: "textShadow") as? Bool ?? true
        textAlign = TextAlign(rawValue: d.string(forKey: "textAlign") ?? "") ?? .center
        boxWidth = d.object(forKey: "boxWidth") as? Double ?? 720
        boxHeight = d.object(forKey: "boxHeight") as? Double ?? 300
        locked = d.object(forKey: "locked") as? Bool ?? false
        heightScale = d.object(forKey: "heightScale") as? Double ?? 0.55
        backgroundColor = RGBA(array: d.array(forKey: "backgroundColor") as? [Double]) ?? RGBA(0, 0, 0)
        backgroundOpacity = d.object(forKey: "backgroundOpacity") as? Double ?? 0.35
        if let o = d.array(forKey: "origin") as? [Double], o.count == 2 {
            origin = CGPoint(x: o[0], y: o[1])
        }
        displayMode = DisplayMode(rawValue: d.string(forKey: "displayMode") ?? "") ?? .all
        duration = d.object(forKey: "duration") as? Double ?? 2
        showHeldModifiers = d.object(forKey: "showHeldModifiers") as? Bool ?? true
    }

    func resetAppearance() {
        fontName = Settings.roundedFont
        fontWeight = .semibold
        fontSize = 32
        textColor = RGBA(1, 1, 1)
        textShadow = true
        textAlign = .center
        boxWidth = 720
        boxHeight = 300
        heightScale = 0.55
        backgroundColor = RGBA(0, 0, 0)
        backgroundOpacity = 0.35
        duration = 2
    }

    func font(size: Double) -> Font {
        switch fontName {
        case Settings.roundedFont: return .system(size: size, weight: fontWeight.weight, design: .rounded)
        case Settings.systemFont: return .system(size: size, weight: fontWeight.weight, design: .default)
        case Settings.monoFont: return .system(size: size, weight: fontWeight.weight, design: .monospaced)
        default: return .custom(fontName, size: size).weight(fontWeight.weight)
        }
    }

    // MARK: - レイアウト

    static let maxEntries = 8
    static let rowSpacing: Double = 10
    static let boxPadding: Double = 12
    static let minBoxWidth: Double = 200
    static let maxBoxWidth: Double = 2400
    static let maxBoxHeight: Double = 1400

    var bubbleHeight: Double { fontSize * 1.3 + fontSize * heightScale * 2 }
    var minBoxHeight: Double { bubbleHeight + Settings.boxPadding * 2 }

    /// ボックスに収まる行数
    var visibleRows: Int {
        let usable = boxHeight - Settings.boxPadding * 2 + Settings.rowSpacing
        return max(1, Int(usable / (bubbleHeight + Settings.rowSpacing)))
    }

    /// ウインドウ＝ボックスの大きさ
    var windowSize: CGSize {
        CGSize(width: boxWidth, height: max(boxHeight, minBoxHeight))
    }

    // MARK: - ColorPicker 用

    var textColorBinding: Binding<Color> {
        Binding(get: { self.textColor.color }, set: { self.textColor = RGBA(color: $0) })
    }

    var backgroundColorBinding: Binding<Color> {
        Binding(get: { self.backgroundColor.color }, set: { self.backgroundColor = RGBA(color: $0) })
    }
}
