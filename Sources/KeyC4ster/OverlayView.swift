import SwiftUI

struct OverlayView: View {
    @ObservedObject var model: OverlayModel
    @ObservedObject var settings: Settings

    private var showsHeld: Bool { settings.showHeldModifiers && !model.heldModifiers.isEmpty }
    private var showsFrame: Bool { settings.showFrame || (model.isHovering && !settings.locked) }

    var body: some View {
        // ボックスに収まる分だけ、新しいものを表示する
        let rows = max(0, settings.visibleRows - (showsHeld ? 1 : 0))
        let shown = Array(model.entries.suffix(rows))
        let bubbleWidth = settings.boxWidth - Settings.boxPadding * 2

        VStack(alignment: settings.textAlign.horizontal, spacing: Settings.rowSpacing) {
            Spacer(minLength: 0)
            ForEach(shown) { entry in
                KeyBubble(text: entry.text, settings: settings, emphasized: entry.isCombo, width: bubbleWidth)
                    .transition(.asymmetric(
                        insertion: .scale(scale: 0.9).combined(with: .opacity),
                        removal: .opacity))
            }
            if showsHeld {
                KeyBubble(text: model.heldModifiers, settings: settings, scale: 0.75, emphasized: false, width: nil)
                    .opacity(0.8)
                    .transition(.opacity)
            }
        }
        .padding(Settings.boxPadding)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .bottom)
        .clipped()
        .background {
            if showsFrame {
                BoxFrame(empty: shown.isEmpty && !showsHeld)
                    .transition(.opacity)
            }
        }
        .animation(.easeOut(duration: 0.15), value: showsFrame)
    }
}

/// マウスを乗せたときの枠とヒント
private struct BoxFrame: View {
    let empty: Bool

    var body: some View {
        ZStack(alignment: .bottomTrailing) {
            RoundedRectangle(cornerRadius: 12)
                .fill(Color.black.opacity(0.12))
            RoundedRectangle(cornerRadius: 12)
                .strokeBorder(style: StrokeStyle(lineWidth: 2, dash: [8, 5]))
                .foregroundStyle(Color.white.opacity(0.8))
            if empty {
                Text("ドラッグで移動・端をドラッグでサイズ変更")
                    .font(.system(size: 13, weight: .medium))
                    .foregroundStyle(.white)
                    .shadow(color: .black.opacity(0.8), radius: 2)
                    .frame(maxWidth: .infinity, maxHeight: .infinity)
            }
            Image(systemName: "arrow.up.left.and.arrow.down.right")
                .font(.system(size: 11, weight: .bold))
                .foregroundStyle(.white)
                .padding(6)
                .background(Circle().fill(Color.black.opacity(0.5)))
                .padding(4)
        }
    }
}

struct KeyBubble: View {
    let text: String
    @ObservedObject var settings: Settings
    var scale: Double = 1
    var emphasized: Bool
    /// nil なら文字の幅に合わせる
    var width: Double?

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
            .frame(width: width.map { max($0, 1) }, alignment: settings.textAlign.alignment)
            .background(
                RoundedRectangle(cornerRadius: radius, style: .continuous)
                    .fill(settings.backgroundColor.color.opacity(settings.backgroundOpacity))
            )
            .overlay(
                RoundedRectangle(cornerRadius: radius, style: .continuous)
                    .strokeBorder(Color.white.opacity(hasBackground ? (emphasized ? 0.3 : 0.12) : 0), lineWidth: 1)
            )
    }
}
