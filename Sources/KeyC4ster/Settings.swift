import Foundation
import Combine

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

final class Settings: ObservableObject {
    static let shared = Settings()
    private let defaults = UserDefaults.standard

    @Published var position: OverlayPosition { didSet { defaults.set(position.rawValue, forKey: "position") } }
    @Published var displayMode: DisplayMode { didSet { defaults.set(displayMode.rawValue, forKey: "displayMode") } }
    @Published var fontSize: Double { didSet { defaults.set(fontSize, forKey: "fontSize") } }
    @Published var duration: Double { didSet { defaults.set(duration, forKey: "duration") } }
    @Published var showHeldModifiers: Bool { didSet { defaults.set(showHeldModifiers, forKey: "showHeldModifiers") } }
    @Published var paused: Bool = false

    static let fontSizes: [(String, Double)] = [("小", 20), ("中", 28), ("大", 40), ("特大", 56)]
    static let durations: [Double] = [1, 2, 3, 5]

    private init() {
        position = OverlayPosition(rawValue: defaults.string(forKey: "position") ?? "") ?? .bottomCenter
        displayMode = DisplayMode(rawValue: defaults.string(forKey: "displayMode") ?? "") ?? .all
        let fs = defaults.double(forKey: "fontSize")
        fontSize = fs > 0 ? fs : 28
        let d = defaults.double(forKey: "duration")
        duration = d > 0 ? d : 2
        showHeldModifiers = defaults.object(forKey: "showHeldModifiers") as? Bool ?? true
    }
}
