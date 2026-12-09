import AppKit
import SwiftUI

/// クリックを透過する、常に最前面の透明ウインドウ
final class OverlayWindow: NSPanel {
    init<Content: View>(rootView: Content) {
        super.init(contentRect: NSRect(x: 0, y: 0, width: 900, height: 420),
                   styleMask: [.borderless, .nonactivatingPanel],
                   backing: .buffered, defer: false)
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        ignoresMouseEvents = true
        level = .screenSaver
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        isReleasedWhenClosed = false
        hidesOnDeactivate = false

        let hosting = NSHostingView(rootView: rootView)
        hosting.wantsLayer = true
        hosting.layer?.backgroundColor = .clear
        contentView = hosting
    }

    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }

    /// マウスカーソルがある画面に配置する
    func reposition(for position: OverlayPosition) {
        let mouse = NSEvent.mouseLocation
        guard let screen = NSScreen.screens.first(where: { NSMouseInRect(mouse, $0.frame, false) }) ?? NSScreen.main
        else { return }
        let area = screen.visibleFrame
        let width = min(area.width, 1000)
        let height = min(area.height, 460)
        let x: CGFloat
        switch position {
        case .bottomLeft, .topLeft: x = area.minX
        case .bottomRight, .topRight: x = area.maxX - width
        default: x = area.midX - width / 2
        }
        let y = position.isTop ? area.maxY - height : area.minY
        let frame = NSRect(x: x, y: y, width: width, height: height)
        if frame != self.frame { setFrame(frame, display: true) }
    }
}
