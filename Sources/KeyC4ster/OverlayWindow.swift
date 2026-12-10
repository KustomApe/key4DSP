import AppKit
import SwiftUI

/// 常に最前面の透明ウインドウ。
/// ボックスの上ではドラッグで移動でき、それ以外の場所ではクリックが下のウインドウへ通る。
final class OverlayWindow: NSPanel {
    /// ボックスの位置（コンテンツ左上原点）
    var bubbleRects: [CGRect] = [] { didSet { updateMouseHandling() } }
    var editMode = false { didSet { updateMouseHandling() } }
    var onHoverChange: ((Bool) -> Void)?
    var onDragEnd: ((NSPoint) -> Void)?

    private(set) var isHovering = false
    private var monitors: [Any] = []
    private var dragStartMouse: NSPoint?
    private var dragStartOrigin: NSPoint = .zero

    init<Content: View>(rootView: Content) {
        super.init(contentRect: NSRect(x: 0, y: 0, width: 800, height: 400),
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
        let local = CGPoint(x: mouse.x - frame.minX, y: frame.maxY - mouse.y)
        let over = isVisible && frame.contains(mouse) &&
            (editMode || bubbleRects.contains { $0.insetBy(dx: -4, dy: -4).contains(local) })
        if ignoresMouseEvents == over { ignoresMouseEvents = !over }
        if over != isHovering {
            isHovering = over
            onHoverChange?(over)
        }
    }

    // ドラッグでウインドウを移動
    override func sendEvent(_ event: NSEvent) {
        switch event.type {
        case .leftMouseDown:
            dragStartMouse = NSEvent.mouseLocation
            dragStartOrigin = frame.origin
            NSCursor.closedHand.push()
        case .leftMouseDragged:
            guard let start = dragStartMouse else { return }
            let now = NSEvent.mouseLocation
            setFrameOrigin(NSPoint(x: dragStartOrigin.x + now.x - start.x,
                                   y: dragStartOrigin.y + now.y - start.y))
        case .leftMouseUp:
            if dragStartMouse != nil {
                dragStartMouse = nil
                NSCursor.pop()
                onDragEnd?(frame.origin)
                updateMouseHandling()
            }
        default:
            super.sendEvent(event)
        }
    }

    /// サイズを変えるときは「下端・横方向の中心」を保つ
    func resize(to size: CGSize) {
        guard frame.size != size else { return }
        let origin = NSPoint(x: frame.midX - size.width / 2, y: frame.minY)
        setFrame(NSRect(origin: origin, size: size), display: true)
    }

    /// マウスがある画面のプリセット位置に配置する
    func place(at position: OverlayPosition, size: CGSize) {
        let mouse = NSEvent.mouseLocation
        guard let screen = NSScreen.screens.first(where: { NSMouseInRect(mouse, $0.frame, false) }) ?? NSScreen.main
        else { return }
        let area = screen.visibleFrame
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
