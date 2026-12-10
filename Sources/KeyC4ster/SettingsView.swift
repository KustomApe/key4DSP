import SwiftUI
import AppKit

struct SettingsView: View {
    @ObservedObject var settings: Settings
    var onTest: () -> Void

    private let families = NSFontManager.shared.availableFontFamilies

    var body: some View {
        VStack(spacing: 0) {
            preview
            Form {
                Section("文字") {
                    Picker("フォント", selection: $settings.fontName) {
                        Text("システム（丸ゴシック）").tag(Settings.roundedFont)
                        Text("システム").tag(Settings.systemFont)
                        Text("システム（等幅）").tag(Settings.monoFont)
                        Divider()
                        ForEach(families, id: \.self) { family in
                            Text(family).tag(family)
                        }
                    }
                    Picker("太さ", selection: $settings.fontWeight) {
                        ForEach(FontWeightOption.allCases, id: \.self) { Text($0.title).tag($0) }
                    }
                    SliderRow(title: "サイズ", value: $settings.fontSize, range: 14...96) { "\(Int($0)) pt" }
                    ColorPicker("文字色", selection: settings.textColorBinding, supportsOpacity: true)
                    Toggle("文字に影をつける", isOn: $settings.textShadow)
                    Picker("文字揃え", selection: $settings.textAlign) {
                        ForEach(TextAlign.allCases, id: \.self) { Text($0.title).tag($0) }
                    }
                    .pickerStyle(.segmented)
                }

                Section("ボックス") {
                    SliderRow(title: "横幅", value: $settings.boxWidth,
                              range: Settings.minBoxWidth...Settings.maxBoxWidth, step: 10) { "\(Int($0)) px" }
                    SliderRow(title: "高さ", value: $settings.boxHeight,
                              range: settings.minBoxHeight...Settings.maxBoxHeight, step: 10) { "\(Int($0)) px" }
                    SliderRow(title: "行の余白", value: $settings.heightScale, range: 0.1...1.2) { "\(Int($0 * 100))%" }
                    Text("画面上のボックスにマウスを乗せると、ドラッグで移動、端や角のドラッグでサイズ変更もできます。")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    ColorPicker("背景色", selection: settings.backgroundColorBinding, supportsOpacity: false)
                    SliderRow(title: "背景の不透明度", value: $settings.backgroundOpacity, range: 0...1) { "\(Int($0 * 100))%" }
                }

                Section("表示") {
                    SliderRow(title: "表示時間", value: $settings.duration, range: 0.5...10, step: 0.5) {
                        String(format: "%.1f 秒", $0)
                    }
                    Picker("表示するキー", selection: $settings.displayMode) {
                        ForEach(DisplayMode.allCases, id: \.self) { Text($0.title).tag($0) }
                    }
                    Toggle("押している修飾キーを表示", isOn: $settings.showHeldModifiers)
                    Toggle("ボックスの枠を常に表示", isOn: $settings.showFrame)
                    Toggle("位置をロック（ボックスの上もクリックを透過）", isOn: $settings.locked)
                }

                Section {
                    HStack {
                        Button("画面でテスト表示", action: onTest)
                        Spacer()
                        Button("見た目を初期設定に戻す") { settings.resetAppearance() }
                    }
                }
            }
            .formStyle(.grouped)
        }
        .frame(width: 480, height: 760)
    }

    /// 透過がわかるように、模様の上にプレビューを表示
    private var preview: some View {
        ZStack {
            LinearGradient(colors: [.orange, .pink, .purple, .blue],
                           startPoint: .topLeading, endPoint: .bottomTrailing)
            Text("Preview  プレビュー  Preview")
                .font(.system(size: 40, weight: .black))
                .foregroundStyle(.white.opacity(0.35))
                .rotationEffect(.degrees(-8))
            KeyBubble(text: "⌘⇧K  hello", settings: settings, emphasized: true, width: nil)
                .padding()
        }
        .frame(height: 150)
        .clipped()
    }
}

struct SliderRow: View {
    let title: String
    @Binding var value: Double
    let range: ClosedRange<Double>
    var step: Double? = nil
    let label: (Double) -> String

    var body: some View {
        HStack {
            Text(title)
            if let step {
                Slider(value: $value, in: range, step: step)
            } else {
                Slider(value: $value, in: range)
            }
            Text(label(value))
                .monospacedDigit()
                .foregroundStyle(.secondary)
                .frame(width: 64, alignment: .trailing)
        }
    }
}
