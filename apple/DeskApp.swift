// SPDX-License-Identifier: MPL-2.0
import SwiftUI
import UIKit
import CoreText
import Metal
import UniformTypeIdentifiers

@main
struct LanguageOSApp: App {
    init() {
        let home = URL.applicationSupportDirectory.appendingPathComponent("LanguageOS")
        setenv("LANGUAGEOS_HOME", home.path, 1)
    }
    var body: some Scene {
        WindowGroup {
            DeskHost().background(Color(red: 0.98, green: 0.97, blue: 0.94).ignoresSafeArea())
        }
    }
}

@_cdecl("ipad_open_url")
func openPortal(_ text: UnsafePointer<CChar>) {
    guard let url = URL(string: String(cString: text)), url.scheme == "https",
          url.host == "languageos.org" else { return }
    DispatchQueue.main.async { UIApplication.shared.open(url) }
}

@_cdecl("ipad_font")
func fontPath(_ text: UnsafePointer<CChar>, _ output: UnsafeMutablePointer<CChar>, _ size: Int) -> Bool {
    let name = String(cString: text)
    let face = ["Arial":"ArialMT", "Arial-Bold":"Arial-BoldMT"][name] ?? name
    let font = CTFontCreateWithName(face as CFString, 14, nil)
    guard let url = CTFontCopyAttribute(font, kCTFontURLAttribute) as? URL else { return false }
    return strlcpy(output, url.path, size) < size
}

@_cdecl("ipad_copy")
func copyText(_ text: UnsafePointer<CChar>) {
    UIPasteboard.general.string = String(cString: text)
}

struct DeskHost: UIViewControllerRepresentable {
    func makeUIViewController(context: Context) -> DeskController { DeskController() }
    func updateUIViewController(_ controller: DeskController, context: Context) {}
}

final class DeskController: UIViewController, UIDocumentPickerDelegate {
    private var fileAction: Int32 = 0
    private var desk: DeskView { view as! DeskView }
    override func loadView() {
        let surface = DeskView(frame: .zero)
        surface.requestFile = { [weak self] action in
            guard let self else { return }
            fileAction = action
            let picker = UIDocumentPickerViewController(forOpeningContentTypes: action >= 4 ? [.folder] : [.text])
            picker.allowsMultipleSelection = false
            picker.delegate = self
            present(picker, animated: true)
        }
        view = surface
    }
    func documentPicker(_ controller: UIDocumentPickerViewController, didPickDocumentsAt urls: [URL]) {
        guard let url = urls.first, let handle = desk.handle else { return }
        let access = url.startAccessingSecurityScopedResource()
        defer { if access { url.stopAccessingSecurityScopedResource() } }
        var issue: NSError?
        let coordinator = NSFileCoordinator()
        if fileAction == 5 {
            coordinator.coordinate(writingItemAt: url, error: &issue) { los_file(handle, 5, $0.path) }
        } else {
            coordinator.coordinate(readingItemAt: url, error: &issue) { file in
                // Installed package folders must remain readable after the picker closes.
                if fileAction == 4 {
                    do {
                        let parent = URL.applicationSupportDirectory.appendingPathComponent("Imports/" + UUID().uuidString)
                        try FileManager.default.createDirectory(at: parent, withIntermediateDirectories: true)
                        let local = parent.appendingPathComponent(file.lastPathComponent)
                        try FileManager.default.copyItem(at: file, to: local)
                        los_file(handle, 4, local.path)
                    } catch { showError(error) }
                } else { los_file(handle, fileAction, file.path) }
            }
        }
        if let issue { showError(issue) }
    }
    private func showError(_ error: Error) {
        let alert = UIAlertController(title: "Could not access the file", message: error.localizedDescription, preferredStyle: .alert)
        alert.addAction(UIAlertAction(title: "OK", style: .default))
        present(alert, animated: true)
    }
}

// UIKit owns the IME. Only committed text reaches the Desk's editable document.
final class Keyboard: UITextView, UITextViewDelegate {
    var send: ((Int32, String) -> Void)?
    override init(frame: CGRect, textContainer: NSTextContainer?) {
        super.init(frame: frame, textContainer: textContainer)
        delegate = self
        autocorrectionType = .no
        autocapitalizationType = .none
        smartQuotesType = .no
        smartDashesType = .no
        let bar = UIToolbar()
        bar.items = [
            UIBarButtonItem(title: "Copy", primaryAction: UIAction { [weak self] _ in self?.send?(4,"") }),
            UIBarButtonItem(title: "Paste", primaryAction: UIAction { [weak self] _ in self?.paste(nil) }),
            UIBarButtonItem(systemItem: .flexibleSpace),
            UIBarButtonItem(title: "Done", primaryAction: UIAction { [weak self] _ in self?.resignFirstResponder() })
        ]
        bar.sizeToFit()
        inputAccessoryView = bar
    }
    required init?(coder: NSCoder) { fatalError() }
    func textViewDidChange(_ textView: UITextView) {
        if markedTextRange != nil { send?(2,text); return }
        let value = text ?? ""
        text = ""
        send?(2,"")
        if !value.isEmpty { send?(0,value) }
    }
    override func deleteBackward() {
        if markedTextRange != nil || hasText { super.deleteBackward() } else { send?(0,"") }
    }
    override func paste(_ sender: Any?) {
        if let value = UIPasteboard.general.string { send?(3,value) }
    }
    override func copy(_ sender: Any?) { send?(4,"") }
}

final class DeskView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }
    private var metal: CAMetalLayer { layer as! CAMetalLayer }
    private(set) var handle: UnsafeMutableRawPointer?
    var requestFile: ((Int32) -> Void)?
    private var timer: CADisplayLink?
    private var momentum = ScrollMomentum()
    private var stoppedByTouch = false
    private var scrollOrigin = CGPoint.zero
    private var wheelOffset: CGFloat = 0
    private let keyboard = Keyboard(frame: CGRect(x: -5,y: -5,width: 1,height: 1), textContainer: nil)
    private var unit: CGFloat = 1
    private var start = CGPoint.zero
    private var last = CGPoint.zero
    private var began: TimeInterval = 0
    private enum Gesture { case waiting, dragging, scrolling }
    private var gesture = Gesture.waiting
    private var saveWork: DispatchWorkItem?
    private var failed = false

    override init(frame: CGRect) {
        super.init(frame: frame)
        isOpaque = true
        keyboard.send = { [weak self] kind, text in
            guard let self, let handle else { return }
            los_input(handle, kind, text)
            if !los_keyboard(handle) { keyboard.resignFirstResponder() }
            scheduleSave()
        }
        addSubview(keyboard)
        NotificationCenter.default.addObserver(self, selector: #selector(save), name: UIApplication.willResignActiveNotification, object: nil)
        let wheel = UIPanGestureRecognizer(target: self, action: #selector(trackpad(_:)))
        wheel.allowedScrollTypesMask = .all
        wheel.allowedTouchTypes = []
        wheel.cancelsTouchesInView = false
        addGestureRecognizer(wheel)
        addGestureRecognizer(UIHoverGestureRecognizer(target: self, action: #selector(hover)))
    }
    required init?(coder: NSCoder) { fatalError() }
    deinit {
        timer?.invalidate()
        if let handle { los_destroy(handle) }
    }
    override func didMoveToWindow() {
        super.didMoveToWindow()
        timer?.invalidate()
        guard window != nil else { save(); return }
        let clock = CADisplayLink(target: self, selector: #selector(displayTick(_:)))
        clock.add(to: .main, forMode: .common)
        timer = clock
    }
    @objc private func displayTick(_ link: CADisplayLink) {
        if momentum.active {
            let dy = momentum.advance(to: link.timestamp)
            if dy != 0 && pointer(3, scrollOrigin, dy) == 0 { momentum.stop() }
            if !momentum.active { scheduleSave() }
        }
        drawFrame()
    }
    @objc private func trackpad(_ pan: UIPanGestureRecognizer) {
        let offset = pan.translation(in: self).y
        switch pan.state {
        case .began:
            saveWork?.cancel()
            momentum.stop()
            scrollOrigin = pan.location(in: self)
            wheelOffset = 0
            fallthrough
        case .changed:
            pointer(3, scrollOrigin, wheelOffset - offset)
            wheelOffset = offset
        case .ended:
            momentum.release(at: CACurrentMediaTime(), speed: -pan.velocity(in: self).y)
            if !momentum.active { scheduleSave() }
        default:
            momentum.stop()
            scheduleSave()
        }
    }
    @objc private func save() {
        momentum.stop()
        saveWork?.cancel()
        if let handle { los_save(handle) }
    }
    private func scheduleSave() {
        saveWork?.cancel()
        let work = DispatchWorkItem { [weak self] in self?.save() }
        saveWork = work
        DispatchQueue.main.asyncAfter(deadline: .now()+0.5, execute: work)
    }
    override func layoutSubviews() {
        super.layoutSubviews()
        guard let window, bounds.width > 0, bounds.height > 0, !failed else { return }
        let scale = window.screen.scale
        unit = min(1, bounds.width/860, bounds.height/610)
        metal.contentsScale = scale
        metal.drawableSize = CGSize(width: (bounds.width*scale).rounded(),height: (bounds.height*scale).rounded())
        if handle == nil {
            handle = los_create(Unmanaged.passUnretained(metal).toOpaque(), Float(bounds.width/unit), Float(bounds.height/unit))
            if handle == nil { reportFailure(); return }
        }
        drawFrame()
    }
    private func reportFailure() {
        failed = true
        let label = UILabel(frame: bounds)
        label.autoresizingMask = [.flexibleWidth,.flexibleHeight]
        label.textAlignment = .center
        label.text = "LanguageOS could not start the Metal display."
        label.backgroundColor = .systemBackground
        addSubview(label)
    }
    private func drawFrame() {
        guard let handle, !failed, window?.windowScene?.activationState == .foregroundActive else { return }
        let size = metal.drawableSize
        if !los_frame(handle, UInt32(size.width), UInt32(size.height), Float(unit * metal.contentsScale)) { reportFailure() }
    }
    @discardableResult private func pointer(_ phase: Int32, _ point: CGPoint, _ dy: CGFloat = 0) -> Int32 {
        guard let handle else { return 0 }
        return los_pointer(handle, phase, Float(point.x/unit), Float(point.y/unit), Float(dy/unit))
    }
    @objc private func hover(_ event: UIHoverGestureRecognizer) {
        pointer(0, event.location(in: self))
    }
    private func press() {
        drawFrame()
        let action = pointer(1,start)
        switch action {
        case 1: keyboard.paste(nil)
        case 2...5: requestFile?(action)
        default: break
        }
    }
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let touch = touches.first else { return }
        saveWork?.cancel()
        stoppedByTouch = momentum.active
        momentum.begin(at: touch.timestamp)
        start = touch.location(in: self)
        scrollOrigin = start
        last = start
        began = touch.timestamp
        let drag = !stoppedByTouch && (pointer(0,start) == 1 || touch.type == .pencil || touch.type == .indirectPointer)
        gesture = drag ? .dragging : .waiting
        if drag { press() }
    }
    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let touch = touches.first else { return }
        let point = touch.location(in: self)
        if gesture == .waiting {
            if hypot(point.x-start.x, point.y-start.y) < 6 { return }
            gesture = touch.timestamp-began >= 0.32 ? .dragging : .scrolling
            if gesture == .dragging { press() }
        }
        if gesture == .dragging { pointer(5,point) }
        else {
            let dy = last.y - point.y
            momentum.moved(by: dy, at: touch.timestamp)
            pointer(3, start, dy)
        }
        last = point
    }
    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        guard let handle else { return }
        if gesture == .waiting && stoppedByTouch { scheduleSave(); return }
        if gesture == .waiting { press() }
        if gesture == .scrolling {
            momentum.release(at: touches.first?.timestamp ?? CACurrentMediaTime())
            if !momentum.active { scheduleSave() }
            return
        }
        pointer(2,touches.first?.location(in:self) ?? last)
        if los_keyboard(handle) { keyboard.becomeFirstResponder() }
        else { keyboard.resignFirstResponder() }
    }
    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        momentum.stop()
        pointer(4,last)
        scheduleSave()
    }
}
