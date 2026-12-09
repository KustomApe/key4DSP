import AppKit
import SwiftUI
import Combine

final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuDelegate {
    private let settings = Settings.shared
    private lazy var model = OverlayModel(settings: settings)
    private let monitor = KeyMonitor()
    private var window: OverlayWindow!
    private var statusItem: NSStatusItem!
    private var retryTimer: Timer?
    private var cancellables = Set<AnyCancellable>()

    func applicationDidFinishLaunching(_ notification: Notification) {
        window = OverlayWindow(rootView: OverlayView(model: model, settings: settings))
        window.reposition(for: settings.position)
        window.orderFrontRegardless()

        setupStatusItem()
        setupMonitor()

        settings.$position
            .sink { [weak self] pos in self?.window.reposition(for: pos) }
            .store(in: &cancellables)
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
        window.reposition(for: settings.position)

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

        let pause = item(settings.paused ? "表示を再開" : "一時停止", #selector(togglePause), key: "p")
        menu.addItem(pause)
        menu.addItem(.separator())

        menu.addItem(submenu("表示位置", OverlayPosition.allCases.map { pos in
            item(pos.title, #selector(setPosition(_:)), represented: pos.rawValue, checked: settings.position == pos)
        }))
        menu.addItem(submenu("文字サイズ", Settings.fontSizes.map { name, size in
            item(name, #selector(setFontSize(_:)), represented: size, checked: settings.fontSize == size)
        }))
        menu.addItem(submenu("表示時間", Settings.durations.map { d in
            item("\(Int(d)) 秒", #selector(setDuration(_:)), represented: d, checked: settings.duration == d)
        }))
        menu.addItem(submenu("表示するキー", DisplayMode.allCases.map { mode in
            item(mode.title, #selector(setDisplayMode(_:)), represented: mode.rawValue, checked: settings.displayMode == mode)
        }))
        menu.addItem(item("押している修飾キーを表示", #selector(toggleHeldModifiers), checked: settings.showHeldModifiers))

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

    @objc private func setPosition(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let pos = OverlayPosition(rawValue: raw) {
            settings.position = pos
            model.push("表示位置: \(pos.title)", isCombo: true)
        }
    }

    @objc private func setFontSize(_ sender: NSMenuItem) {
        if let size = sender.representedObject as? Double {
            settings.fontSize = size
            model.push("Aa ⌘K", isCombo: true)
        }
    }

    @objc private func setDuration(_ sender: NSMenuItem) {
        if let d = sender.representedObject as? Double { settings.duration = d }
    }

    @objc private func setDisplayMode(_ sender: NSMenuItem) {
        if let raw = sender.representedObject as? String, let mode = DisplayMode(rawValue: raw) {
            settings.displayMode = mode
        }
    }

    @objc private func toggleHeldModifiers() { settings.showHeldModifiers.toggle() }

    @objc private func openPrivacySettings() {
        KeyMonitor.requestPermission()
        if let url = URL(string: "x-apple.systempreferences:com.apple.preference.security?Privacy_ListenEvent") {
            NSWorkspace.shared.open(url)
        }
    }

    @objc private func quit() { NSApp.terminate(nil) }
}
