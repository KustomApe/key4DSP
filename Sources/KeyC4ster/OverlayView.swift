import SwiftUI

/// ボックスの位置を集めてウインドウに伝える（ボックスの上だけマウスを受け付けるため）
struct BubbleRectsKey: PreferenceKey {
    static var defaultValue: [CGRect] = []
    static func reduce(value: inout [CGRect], nextValue: () -> [CGRect]) { value += nextValue() }
}

extension View {
    func reportBubbleRect() -> some View {
        background(GeometryReader { geo in
            Color.clear.preference(key: BubbleRectsKey.self, value: [geo.frame(in: .named("overlay"))])
        })
    }
}

struct OverlayView: View {
    @ObservedObject var model: OverlayModel
    @ObservedObject var settings: Settings
    var onBubbleRectsChange: ([CGRect]) -> Void

    var body: some View {
        VStack(alignment: settings.textAlign.horizontal, spacing: Settings.rowSpacing) {
            Spacer(minLength: 0)
            if settings.editMode && model.entries.isEmpty {
                KeyBubble(text: "ドラッグして移動", settings: settings, emphasized: true)
                    .reportBubbleRect()
            }
            ForEach(model.entries) { entry in
                KeyBubble(text: entry.text, settings: settings, emphasized: entry.isCombo)
                    .reportBubbleRect()
                    .transition(.asymmetric(
                        insertion: .scale(scale: 0.9).combined(with: .opacity),
                        removal: .opacity))
            }
            if settings.showHeldModifiers && !model.heldModifiers.isEmpty {
                KeyBubble(text: model.heldModifiers, settings: settings, scale: 0.75,
                          emphasized: false, fixedWidth: false)
                    .opacity(0.8)
                    .transition(.opacity)
            }
        }
        .frame(width: settings.boxWidth)
        .padding(Settings.windowMargin)
        .frame(maxWidth: .infinity, maxHeight: .infinity)
        .overlay {
            if settings.editMode {
                RoundedRectangle(cornerRadius: 12)
                    .strokeBorder(style: StrokeStyle(lineWidth: 2, dash: [8, 5]))
                    .foregroundStyle(Color.white.opacity(0.7))
            }
        }
        .coordinateSpace(name: "overlay")
        .onPreferenceChange(BubbleRectsKey.self, perform: onBubbleRectsChange)
    }
}

struct KeyBubble: View {
    let text: String
    @ObservedObject var settings: Settings
    var scale: Double = 1
    var emphasized: Bool
    var fixedWidth = true

    var body: some View {
        let size = settings.fontSize * scale
        let radius = size * 0.45
        let hasBackground = settings.backgroundOpacity > 0.01

        Text(text)
            .font(settings.font(size: size))
            .foregroundStyle(settings.textColor.color)
            .lineLimit(1)
            .truncationMode(.head) // 長い入力は先頭を省略して最新を見せる
            .shadow(color: settings.textShadow ? .black.opacity(0.85) : .clear, radius: 2.5, y: 1)
            .padding(.horizontal, size * 0.6)
            .padding(.vertical, size * settings.heightScale)
            .frame(width: fixedWidth ? settings.boxWidth : nil, alignment: settings.textAlign.alignment)
            .background(
                RoundedRectangle(cornerRadius: radius, style: .continuous)
                    .fill(settings.backgroundColor.color.opacity(settings.backgroundOpacity))
            )
            .overlay(
                RoundedRectangle(cornerRadius: radius, style: .continuous)
                    .strokeBorder(Color.white.opacity(hasBackground ? (emphasized ? 0.3 : 0.12) : 0), lineWidth: 1)
            )
            .contentShape(Rectangle())
    }
}
