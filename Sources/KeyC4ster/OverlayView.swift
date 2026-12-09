import SwiftUI

struct OverlayView: View {
    @ObservedObject var model: OverlayModel
    @ObservedObject var settings: Settings

    private var horizontalAlignment: HorizontalAlignment {
        switch settings.position {
        case .bottomLeft, .topLeft: return .leading
        case .bottomRight, .topRight: return .trailing
        default: return .center
        }
    }

    private var frameAlignment: Alignment {
        switch settings.position {
        case .bottomLeft: return .bottomLeading
        case .bottomCenter: return .bottom
        case .bottomRight: return .bottomTrailing
        case .topLeft: return .topLeading
        case .topCenter: return .top
        case .topRight: return .topTrailing
        }
    }

    var body: some View {
        VStack(alignment: horizontalAlignment, spacing: 10) {
            ForEach(model.entries) { entry in
                KeyBubble(text: entry.text, fontSize: settings.fontSize, emphasized: entry.isCombo)
                    .transition(.asymmetric(
                        insertion: .scale(scale: 0.85).combined(with: .opacity),
                        removal: .opacity))
            }
            if settings.showHeldModifiers && !model.heldModifiers.isEmpty {
                KeyBubble(text: model.heldModifiers, fontSize: settings.fontSize * 0.75, emphasized: false)
                    .opacity(0.7)
                    .transition(.opacity)
            }
        }
        .padding(24)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: frameAlignment)
    }
}

struct KeyBubble: View {
    let text: String
    let fontSize: Double
    let emphasized: Bool

    var body: some View {
        Text(text)
            .font(.system(size: fontSize, weight: .semibold, design: .rounded))
            .foregroundStyle(.white)
            .lineLimit(1)
            .padding(.horizontal, fontSize * 0.6)
            .padding(.vertical, fontSize * 0.3)
            .background(
                RoundedRectangle(cornerRadius: fontSize * 0.45, style: .continuous)
                    .fill(Color.black.opacity(0.78))
            )
            .overlay(
                RoundedRectangle(cornerRadius: fontSize * 0.45, style: .continuous)
                    .strokeBorder(Color.white.opacity(emphasized ? 0.35 : 0.12), lineWidth: 1)
            )
            .shadow(color: .black.opacity(0.3), radius: 8, y: 3)
    }
}
