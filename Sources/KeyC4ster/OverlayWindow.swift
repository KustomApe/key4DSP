import AppKit
import SwiftUI

/// 常に最前面の透明ウインドウ（＝ボックス）。
/// マウスを乗せると枠が表示され、内側のドラッグで移動、端や角のドラッグでサイズ変更できる。
/// ロック中や、ボックスの外ではクリックが下のウインドウへ通る。
final class OverlayWindow: NSPanel {
    var locked = false { didSet { updateMouseHandling() } }
    var minBoxSize = CGSize(width: 200, height: 60)
    var onHoverChange: ((Bool) -> Void)?
    /// ドラッグ中のサイズ変更（ライブ）
    var onResize: ((CGSize) -> Void)?
    /// ドラッグ完了時の位置
    var onDragEnd: ((NSPoint) -> Void)?

    private(set) var isHovering = false
    private var monitors: [Any] = []

    private struct Edges: OptionSet {
        let rawValue: Int
        static let left = Edges(rawValue: 1), right = Edges(rawValue: 2)
        static let bottom = Edges(rawValue: 4), top = Edges(rawValue: 8)
    }

    private var dragStartMouse: NSPoint?
    private var dragStartFrame: NSRect = .zero
    private var dragEdges: Edges = []
    private let edgeZone: CGFloat = 12

    init<Content: View>(rootView: Content) {
        super.init(contentRect: NSRect(x: 0, y: 0, width: 720, height: 300),
                   styleMask: [.borderless, .nonactivatingPanel],
                   backing: .buffered, defer: false)
        isOpaque = false
        backgroundColor = .clear
        hasShadow = false
        ignoresMouseEvents = true
        acceptsMouseMovedEvents = true
        level = .screenSaver
        collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .stationary, .ignoresCycle]
        isReleasedWhenClosed = false
        hidesOnDeactivate = false

        let hosting = NSHostingView(rootView: rootView)
        hosting.wantsLayer = true
        hosting.layer?.backgroundColor = .clear
        contentView = hosting

        // マウス移動の監視（マウスイベントは入力監視の許可なしで取得できる）
        let events: NSEvent.EventTypeMask = [.mouseMoved, .leftMouseUp]
        if let global = NSEvent.addGlobalMonitorForEvents(matching: events, handler: { [weak self] _ in
            self?.updateMouseHandling()
        }) { monitors.append(global) }
        if let local = NSEvent.addLocalMonitorForEvents(matching: events, handler: { [weak self] event in
            self?.updateMouseHandling()
            return event
        }) { monitors.append(local) }
    }

    override var canBecomeKey: Bool { false }
    override var canBecomeMain: Bool { false }

    /// カーソルがボックス上にあるときだけマウスを受け付ける
    func updateMouseHandling() {
        guard dragStartMouse == nil else { return }
        let mouse = NSEvent.mouseLocation
        let over = !locked && isVisible && frame.contains(mouse)
        if ignoresMouseEvents == over { ignoresMouseEvents = !over }
        if over { cursor(for: edges(at: mouse)).set() }
        if over != isHovering {
            isHovering = over
            if !over { NSCursor.arrow.set() }
            onHoverChange?(over)
        }
    }

    private func edges(at mouse: NSPoint) -> Edges {
        var e: Edges = []
        if mouse.x - frame.minX < edgeZone { e.insert(.left) }
        if frame.maxX - mouse.x < edgeZone { e.insert(.right) }
        if mouse.y - frame.minY < edgeZone { e.insert(.bottom) }
        if frame.maxY - mouse.y < edgeZone { e.insert(.top) }
        return e
    }

    private func cursor(for edges: Edges) -> NSCursor {
        if edges.isEmpty { return .openHand }
        if edges == .left || edges == .right { return .resizeLeftRight }
        if edges == .top || edges == .bottom { return .resizeUpDown }
        return .crosshair // 角
    }

    // ドラッグで移動・サイズ変更
    override func sendEvent(_ event: NSEvent) {
        switch event.type {
        case .leftMouseDown:
            dragStartMouse = NSEvent.mouseLocation
            dragStartFrame = frame
            dragEdges = edges(at: NSEvent.mouseLocation)
            if dragEdges.isEmpty { NSCursor.closedHand.set() }
        case .leftMouseDragged:
            guard let start = dragStartMouse else { return }
            let now = NSEvent.mouseLocation
            let dx = now.x - start.x, dy = now.y - start.y
            var f = dragStartFrame
            if dragEdges.isEmpty {
                f.origin.x += dx
                f.origin.y += dy
                setFrameOrigin(f.origin)
                return
            }
            if dragEdges.contains(.right) { f.size.width = max(minBoxSize.width, dragStartFrame.width + dx) }
            if dragEdges.contains(.left) {
                f.size.width = max(minBoxSize.width, dragStartFrame.width - dx)
                f.origin.x = dragStartFrame.maxX - f.width
            }
            if dragEdges.contains(.top) { f.size.height = max(minBoxSize.height, dragStartFrame.height + dy) }
            if dragEdges.contains(.bottom) {
                f.size.height = max(minBoxSize.height, dragStartFrame.height - dy)
                f.origin.y = dragStartFrame.maxY - f.height
            }
            f = f.integral
            setFrame(f, display: true)
            onResize?(f.size)
        case .leftMouseUp:
            if dragStartMouse != nil {
                dragStartMouse = nil
                onDragEnd?(frame.origin)
                updateMouseHandling()
            }
        default:
            super.sendEvent(event)
        }
    }

    /// 設定からサイズを変えるときは「下端・横方向の中心」を保つ
    func resize(to size: CGSize) {
        guard dragStartMouse == nil, frame.size != size else { return }
        let origin = NSPoint(x: frame.midX - size.width / 2, y: frame.minY)
        setFrame(NSRect(origin: origin, size: size), display: true)
    }

    /// マウスがある画面のプリセット位置に配置する
    func place(at position: OverlayPosition, size: CGSize) {
        let mouse = NSEvent.mouseLocation
        guard let screen = NSScreen.screens.first(where: { NSMouseInRect(mouse, $0.frame, false) }) ?? NSScreen.main
        else { return }
        let area = screen.visibleFrame.insetBy(dx: 8, dy: 8)
        let x: CGFloat
        switch position {
        case .bottomLeft, .topLeft: x = area.minX
        case .bottomRight, .topRight: x = area.maxX - size.width
        default: x = area.midX - size.width / 2
        }
        let y = position.isTop ? area.maxY - size.height : area.minY
        setFrame(NSRect(x: x, y: y, width: size.width, height: size.height), display: true)
    }
}
