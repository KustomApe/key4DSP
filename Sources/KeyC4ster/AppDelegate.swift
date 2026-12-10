import AppKit
import SwiftUI
import Combine

final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuDelegate {
    private let settings = Settings.shared
    private lazy var model = OverlayModel(settings: settings)
    private let monitor = KeyMonitor()
    private var window: OverlayWindow!
    private var settingsWindow: NSWindow?
    private var statusItem: NSStatusItem!
    private var retryTimer: Timer?
    private var cancellables = Set<AnyCancellable>()

    func applicationDidFinishLaunching(_ notification: Notification) {
        window = OverlayWindow(rootView: OverlayView(model: model, settings: settings))
        window.onHoverChange = { [weak self] hovering in self?.model.isHovering = hovering }
        window.onResize = { [weak self] size in
            self?.settings.boxWidth = Double(size.width)
            self?.settings.boxHeight = Double(size.height)
        }
        window.onDragEnd = { [weak self] origin in self?.settings.origin = origin }
        applySettings()
        placeInitially()
        window.orderFrontRegardless()

        // 見た目の設定が変わったらウインドウサイズを合わせる
        settings.objectWillChange
            .sink { [weak self] in DispatchQueue.main.async { self?.applySettings() } }
            .store(in: &cancellables)

        setupStatusItem()
        setupMonitor()
    }

    private func placeInitially() {
        let size = settings.windowSize
        if let origin = settings.origin,
           NSScreen.screens.contains(where: { $0.visibleFrame.intersects(NSRect(origin: origin, size: size)) }) {
            window.setFrame(NSRect(origin: origin, size: size), display: true)
        } else {
            window.place(at: .bottomCenter, size: size)
        }
    }

    private func applySettings() {
        window.resize(to: settings.windowSize)
        window.locked = settings.locked
        window.minBoxSize = CGSize(width: Settings.minBoxWidth, height: settings.minBoxHeight)
    }

    // MARK: - キー監視

    private func setupMonitor() {
        monitor.onKeyDown = { [weak self] keyCode, flags, event, isRepeat in
            self?.handleKeyDown(keyCode: keyCode, flags: flags, event: event, isRepeat: isRepeat)
        }
        monitor.onFlagsChanged = { [weak self] flags in
            guard let self, !self.settings.paused else { return }
            self.model.setHeldModifiers(KeyFormatter.modifierSymbols(flags))
        }

        if !KeyMonitor.hasPermission { KeyMonitor.requestPermission() }
        if monitor.start() {
            model.push("KeyC4ster ⌨︎", isCombo: true)
        } else {
            model.push("入力監視の許可が必要です", isCombo: true)
            // 許可されるまで定期的に再試行
            retryTimer = Timer.scheduledTimer(withTimeInterval: 2, repeats: true) { [weak self] timer in
                guard let self else { return }
                if self.monitor.start() {
                    timer.invalidate()
                    self.model.push("KeyC4ster ⌨︎", isCombo: true)
                }
            }
        }
    }

    private func handleKeyDown(keyCode: Int64, flags: CGEventFlags, event: CGEvent, isRepeat: Bool) {
        guard !settings.paused else { return }

        if isRepeat {
            model.touchLast()
            return
        }

        let label = KeyFormatter.keyLabel(keyCode: keyCode, event: event)
        let isSpecial = KeyFormatter.specialKeys[keyCode] != nil

        if KeyFormatter.hasCommandLikeModifier(flags) {
            // ⌘⇧K のようなショートカット。文字キーは大文字で表示（Shift は記号で表す）
            let key = isSpecial ? label : label.uppercased()
            model.push(KeyFormatter.modifierSymbols(flags) + key, isCombo: true)
        } else if isSpecial && flags.contains(.maskShift) {
            model.push("⇧" + label, isCombo: true)
        } else if settings.displayMode == .all {
            model.push(label, isCombo: false)
        }
    }

    // MARK: - メニューバー

    private func setupStatusItem() {
        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        if let button = statusItem.button {
            button.image = NSImage(systemSymbolName: "keyboard", accessibilityDescription: "KeyC4ster")
        }
        let menu = NSMenu()
        menu.delegate = self
        statusItem.menu = menu
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()

        menu.addItem(item(settings.paused ? "表示を再開" : "一時停止", #selector(togglePause), key: "p"))
        menu.addItem(item("ボックスの枠を常に表示", #selector(toggleShowFrame), checked: settings.showFrame))
        menu.addItem(item("位置をロック（クリックを透過）", #selector(toggleLocked), checked: settings.locked))
        menu.addItem(submenu("位置をリセット", OverlayPosition.allCases.map { pos in
            item(pos.title, #selector(resetPosition(_:)), represented: pos.rawValue)
        }))
        menu.addItem(submenu("表示するキー", DisplayMode.allCases.map { mode in
            item(mode.title, #selector(setDisplayMode(_:)), represented: mode.rawValue, checked: settings.displayMode == mode)
        }))
        menu.addItem(item("設定…", #selector(openSettings), key: ","))

        menu.addItem(.separator())
        let status = NSMenuItem(title: monitor.isRunning ? "● 監視中" : "○ 入力監視の許可待ち", action: nil, keyEquivalent: "")
        status.isEnabled = false
        menu.addItem(status)
        menu.addItem(item("入力監視の設定を開く…", #selector(openPrivacySettings)))
        menu.addItem(.separator())
        menu.addItem(item("KeyC4ster を終了", #selector(quit), key: "q"))
    }

    private func item(_ title: String, _ action: Selector, key: String = "", represented: Any? = nil, checked: Bool = false) -> NSMenuItem {
        let i = NSMenuItem(title: title, action: action, keyEquivalent: key)
        i.target = self
        i.representedObject = represented
        i.state = checked ? .on : .off
        return i
    }

    private func submenu(_ title: String, _ items: [NSMenuItem]) -> NSMenuItem {
        let parent = NSMenuItem(title: title, action: nil, keyEquivalent: "")
        let sub = NSMenu()
        items.forEach(sub.addItem)
        parent.submenu = sub
        return parent
    }

    @objc private func togglePause() {
        settings.paused.toggle()
        model.clear()
        if settings.paused { window.orderOut(nil) } else { window.orderFrontRegardless() }
    }

    @objc private func toggleShowFrame() { settings.showFrame.toggle() }

    @objc private func toggleLocked() {
        settings.locked.toggle()
        model.push(settings.locked ? "位置をロックしました" : "ドラッグで移動できます", isCombo: true)
    }

    @objc private func resetPosition(_ sender: NSMenuItem) {
        guard let raw = sender.representedObject as? String, let pos = OverlayPosition(rawValue: raw) else { return }
        window.place(at: pos, size: settings.windowSize)
        settings.origin = window.frame.origin
        model.push("表示位置: \(pos.title)", isCombo: true)
    }

    @objc private func setDisplayMode(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let mode = DisplayMode(rawValue: raw) {
            settings.displayMode = mode
        }
    }

    @objc private func openSettings() {
        if settingsWindow == nil {
            let view = SettingsView(settings: settings) { [weak self] in
                self?.model.push("⌘⇧K", isCombo: true)
                self?.model.push("Hello, KeyC4ster ↩", isCombo: false)
            }
            let w = NSWindow(contentViewController: NSHostingController(rootView: view))
            w.title = "KeyC4ster 設定"
            w.styleMask = [.titled, .closable, .miniaturizable]
            w.isReleasedWhenClosed = false
            w.center()
            settingsWindow = w
        }
        NSApp.activate(ignoringOtherApps: true)
        settingsWindow?.makeKeyAndOrderFront(nil)
    }

    @objc private func openPrivacySettings() {
        KeyMonitor.requestPermission()
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent") {
            NSWorkspace.shared.open(url)
        }
    }

    @objc private func quit() { NSApp.terminate(nil) }
}
