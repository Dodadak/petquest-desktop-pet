import AppKit
import Compression
import UniformTypeIdentifiers


enum PetState {
    case idle
    case walk
    case chase
    case petted
    case dragged
    case jumpPrep
    case falling
    case landing
    case crash
    case dizzy
    case recover
    case lyingDown
    case sleep
    case wakeUp
    case goClimb
    case hang
    case pullUp
    case wallBump
    case wallHit
    case goUnder
    case grabUnder
    case hangUnder
    case sitDown
    case sitting
    case sitUp
    case special
}


struct SpecialAction {
    let title: String
    let tag: String
    let importTags: [(String, String)]
    let moves: Bool
    let start: @MainActor (PetController) -> Void
    let tick: @MainActor (PetController, CGFloat, ClosedRange<CGFloat>) -> Void
    let play: @MainActor (PetController) -> Void
}

var specialActions: [SpecialAction] = []

var extraMenuItems: [@MainActor (NSMenu, PetController?) -> Void] = []


struct SpriteTag: Decodable {
    let from: Int
    let to: Int
    let duration: Int
}

struct SpriteInfo: Decodable {
    let cellWidth: Int
    let cellHeight: Int
    let frameCount: Int
    let standHeight: Int
    let footPad: Int?
    let walkSpeed: CGFloat
    let tags: [String: SpriteTag]
    let faceSize: Int?
    let faces: [String]?
    let facesFile: String?
    let dizzyHold: Double?
}

@MainActor
final class Sprite {
    let info: SpriteInfo
    let faces: [String: CGImage]
    let frameTop: [Int]
    let frameLeft: [Int]
    let frameRight: [Int]
    private let packed: [Data]
    private let opaque: [UInt64]
    private let colorSpace: CGColorSpace
    private var unpacked: [(frame: Int, image: CGImage)] = []

    init?(name: String, dlc: String? = nil) {
        func load(_ name: String, _ ext: String) -> Data? {
            if let dlc { return CharacterImporter.DLCFiles.data("\(dlc)/\(name).\(ext)") }
            if let d = try? Data(contentsOf: CharacterImporter.location(of: name).appendingPathComponent("\(name).\(ext)")) { return d }
            if let d = CharacterImporter.DLCFiles.data("characters/\(name).\(ext)") { return d }
            return Bundle.main.url(forResource: name, withExtension: ext).flatMap { try? Data(contentsOf: $0) }
        }
        guard let json = load(name, "json"),
              let info = try? JSONDecoder().decode(SpriteInfo.self, from: json),
              info.frameCount > 0, info.cellWidth > 0, info.cellHeight > 0,
              let strip = load(name, "png").flatMap({ data in
                  CGImageSourceCreateWithData(data as CFData, nil).flatMap {
                      CGImageSourceCreateImageAtIndex($0, 0, [kCGImageSourceShouldCacheImmediately: true] as CFDictionary)
                  }
              })
        else { return nil }

        self.info = info
        var faces: [String: CGImage] = [:]
        if let names = info.faces, let size = info.faceSize,
           let faceStrip = load(info.facesFile ?? "faces", "png").flatMap({ NSBitmapImageRep(data: $0)?.cgImage }) {
            for (i, face) in names.enumerated() {
                faces[face] = faceStrip.cropping(to: CGRect(x: i * size, y: 0, width: size, height: size))
            }
        }
        self.faces = faces

        let cw = info.cellWidth, ch = info.cellHeight, size = cw * ch * 4
        let space = strip.colorSpace ?? CGColorSpace(name: CGColorSpace.sRGB)!
        colorSpace = space
        var buf = [UInt8](repeating: 0, count: size)
        var out = [UInt8](repeating: 0, count: size + size / 255 + 64)
        var packed: [Data] = [], bits = [UInt64](repeating: 0, count: (info.frameCount * cw * ch + 63) / 64)
        var tops: [Int] = [], lefts: [Int] = [], rights: [Int] = []
        for i in 0..<info.frameCount {
            let n = buf.withUnsafeMutableBytes { raw -> Int in
                raw.initializeMemory(as: UInt8.self, repeating: 0)
                if let cell = strip.cropping(to: CGRect(x: i * cw, y: 0, width: cw, height: ch)),
                   let ctx = CGContext(data: raw.baseAddress, width: cw, height: ch, bitsPerComponent: 8, bytesPerRow: cw * 4,
                                       space: space, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) {
                    ctx.draw(cell, in: CGRect(x: 0, y: 0, width: cw, height: ch))
                }
                return compression_encode_buffer(&out, out.count, raw.bindMemory(to: UInt8.self).baseAddress!, size, nil, COMPRESSION_LZ4)
            }
            guard n > 0 else { return nil }
            packed.append(Data(out[0..<n]))
            let base = i * cw * ch
            var top = -1, cols = [Bool](repeating: false, count: cw)
            for y in 0..<ch {
                for x in 0..<cw where buf[(y * cw + x) * 4 + 3] > 50 {
                    bits[(base + y * cw + x) >> 6] |= 1 << UInt64((base + y * cw + x) & 63)
                    if top < 0 { top = y }
                    if y % 2 == 0 { cols[x] = true }
                }
            }
            tops.append(max(top, 0))
            lefts.append(cols.firstIndex(of: true) ?? 0)
            rights.append(cols.lastIndex(of: true) ?? cw - 1)
        }
        self.packed = packed
        opaque = bits
        frameTop = tops
        frameLeft = lefts
        frameRight = rights
    }

    func frame(_ i: Int) -> CGImage {
        if let hit = unpacked.firstIndex(where: { $0.frame == i }) {
            let entry = unpacked.remove(at: hit)
            unpacked.insert(entry, at: 0)
            return entry.image
        }
        let cw = info.cellWidth, ch = info.cellHeight, size = cw * ch * 4
        var px = Data(count: size)
        px.withUnsafeMutableBytes { dst in
            packed[i].withUnsafeBytes { src in
                _ = compression_decode_buffer(dst.bindMemory(to: UInt8.self).baseAddress!, size,
                                              src.bindMemory(to: UInt8.self).baseAddress!, src.count, nil, COMPRESSION_LZ4)
            }
        }
        let image = CGImage(width: cw, height: ch, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: cw * 4, space: colorSpace,
                            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.premultipliedLast.rawValue),
                            provider: CGDataProvider(data: px as CFData)!, decode: nil, shouldInterpolate: true, intent: .defaultIntent)!
        unpacked.insert((i, image), at: 0)
        if unpacked.count > 64 { unpacked.removeLast() }
        return image
    }

    func isOpaque(frame: Int, x: Int, y: Int) -> Bool {
        guard x >= 0, y >= 0, x < info.cellWidth, y < info.cellHeight else { return false }
        let p = (frame * info.cellHeight + y) * info.cellWidth + x
        return opaque[p >> 6] & (1 << UInt64(p & 63)) != 0
    }

    lazy var seatDepth: CGFloat = {
        guard let t = info.tags["SitIdle"] else { return 0 }
        let groundRow = info.cellHeight - (info.footPad ?? 4) - 1
        let width = (0..<info.cellHeight).map { y in (0..<info.cellWidth).filter { isOpaque(frame: t.from, x: $0, y: y) }.count }
        let rows = width.indices.filter { width[$0] > 0 }
        guard let top = rows.first, let bottom = rows.last else { return 0 }
        let mid = (top + bottom) / 2
        let widest = width[mid...bottom].max() ?? 0
        guard let seat = (mid...bottom).last(where: { width[$0] >= widest * 3 / 4 }) else { return 0 }
        return CGFloat(max(0, groundRow - seat))
    }()

    func length(_ tag: String) -> CGFloat {
        guard let t = info.tags[tag] else { return 0 }
        return CGFloat((t.to - t.from + 1) * t.duration) / 1000
    }
}


@MainActor
final class PetView: NSView {
    weak var controller: PetController?
    let sprite: Sprite
    var characterHeight: CGFloat { 85 * min(1, CGFloat(sprite.info.standHeight) / 172) }
    var spriteScale: CGFloat { characterHeight / CGFloat(sprite.info.standHeight) }
    let baseY: CGFloat = 8
    var cellPad: CGFloat { CGFloat(sprite.info.footPad ?? 4) }
    var footY: CGFloat { baseY + cellPad * spriteScale }

    var state: PetState = .idle
    var animation = "IdleFront"
    var animSpeed: CGFloat = 1
    var animLoops = true
    var animTime: CGFloat = 0
    var time: CGFloat = 0
    var squashX: CGFloat = 1
    var squashY: CGFloat = 1
    var heartTimer: CGFloat = 0
    var heightAboveGround: CGFloat = 0
    var mirrored = false

    let smoothTags: Set<String> = ["LieDown", "SleepLie", "WakeUp", "Recover", "Crash", "Dizzy"]
    var shownFrame = -1
    var shownTag = ""
    var prevFrame = -1
    var blend: CGFloat = 1
    var blendSpeed: CGFloat = 1

    var face: String?
    var faceTimer: CGFloat = 0
    var faceAge: CGFloat = 0
    var note: String?
    var noteTimer: CGFloat = 0

    func showNote(_ text: String?, for seconds: CGFloat) {
        note = text
        noteTimer = text == nil ? 0 : seconds
        needsDisplay = true
    }

    init(frame: NSRect, sprite: Sprite) {
        self.sprite = sprite
        super.init(frame: frame)
    }

    required init?(coder: NSCoder) { fatalError() }

    override var isFlipped: Bool { false }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

    func play(_ name: String, speed: CGFloat = 1, loop: Bool = true) {
        animSpeed = speed
        animLoops = loop
        if animation != name {
            animation = name
            animTime = 0
        }
    }

    func advance(_ dt: CGFloat) {
        let f = currentFrame
        if f != shownFrame {
            if shownFrame >= 0 && (smoothTags.contains(animation) || smoothTags.contains(shownTag)) {
                prevFrame = shownFrame
                blend = 0
                let ms = CGFloat(sprite.info.tags[animation]?.duration ?? 200) / 1000 / max(animSpeed, 0.1)
                blendSpeed = 1 / (animation == "SleepLie" ? 0.5 : min(0.16, ms * 0.8))
                if ["LieDown", "SleepLie", "WakeUp"].contains(animation) {
                    squashY = min(squashY, 0.96)
                    squashX = max(squashX, 1.03)
                }
            } else {
                blend = 1
            }
            shownFrame = f
            shownTag = animation
        }
        if blend < 1 { blend = min(1, blend + dt * blendSpeed) }
    }

    private struct DrawKey: Equatable {
        let frame: Int, state: PetState, height: CGFloat, squashX: CGFloat, squashY: CGFloat, mirrored: Bool
    }
    private var drawnKey: DrawKey?

    func redrawIfChanged() {
        let moving = blend < 1 || heartTimer > 0 || (face != nil && faceTimer > 0) || noteTimer > 0
            || [.sleep, .hang, .dizzy].contains(state) || (state == .dragged && sprite.info.tags["ScruffHold"] == nil)
        let key = moving ? nil : DrawKey(frame: currentFrame, state: state, height: heightAboveGround,
                                         squashX: squashX, squashY: squashY, mirrored: mirrored)
        if key == nil || key != drawnKey { needsDisplay = true }
        drawnKey = key
    }

    func showFace(_ name: String, for seconds: CGFloat = 1.8) {
        if face != name || faceTimer <= 0 { faceAge = 0 }
        face = name
        faceTimer = seconds
    }

    var currentFrame: Int {
        guard let tag = sprite.info.tags[animation] else { return 0 }
        let count = tag.to - tag.from + 1
        let step = Int(animTime * 1000 / CGFloat(tag.duration))
        return tag.from + (animLoops ? step % count : min(step, count - 1))
    }

    var spriteRect: NSRect {
        let w = CGFloat(sprite.info.cellWidth) * spriteScale
        let h = CGFloat(sprite.info.cellHeight) * spriteScale
        return NSRect(x: (bounds.width - w) / 2, y: baseY, width: w, height: h)
    }

    func topOffset(frame f: Int) -> CGFloat {
        spriteRect.maxY - CGFloat(sprite.frameTop[f]) * spriteScale
    }

    func topOffset(_ tag: String) -> CGFloat {
        let f = sprite.info.tags[tag]?.from ?? 0
        return spriteRect.maxY - CGFloat(sprite.frameTop[f]) * spriteScale
    }

    var headTop: CGFloat {
        spriteRect.maxY - CGFloat(sprite.frameTop[currentFrame]) * spriteScale
    }

    func isOverCharacter(_ p: NSPoint) -> Bool {
        let r = spriteRect
        var x = Int((p.x - r.minX) / spriteScale)
        if mirrored { x = sprite.info.cellWidth - 1 - x }
        let y = Int((r.maxY - p.y) / spriteScale)
        return sprite.isOpaque(frame: currentFrame, x: x, y: y)
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let ctx = NSGraphicsContext.current?.cgContext else { return }
        let r = spriteRect

        if ![.dragged, .hang, .pullUp, .grabUnder, .hangUnder].contains(state) {
            let s = max(0.3, 1 - heightAboveGround / 300)
            let wide: CGFloat = [.sleep, .lyingDown, .crash, .dizzy].contains(state) ? 1.6
                : [.sitDown, .sitting, .sitUp].contains(state) ? 1.2 : 1
            NSColor(white: 0, alpha: 0.2 * s).setFill()
            NSBezierPath(ovalIn: NSRect(x: bounds.midX - 30 * s * wide, y: footY - 5 - min(heightAboveGround, 0),
                                        width: 60 * s * wide, height: 9 * s)).fill()
        }

        ctx.saveGState()
        ctx.interpolationQuality = .high
        ctx.translateBy(x: r.midX, y: r.minY)
        if state == .dragged && sprite.info.tags["ScruffHold"] == nil {
            ctx.translateBy(x: 0, y: r.height * 0.8)
            ctx.rotate(by: sin(time * 9) * 0.1)
            ctx.translateBy(x: 0, y: -r.height * 0.8)
        } else if state == .hang {
            let pivot = r.height - CGFloat(sprite.frameTop[currentFrame]) * spriteScale
            ctx.translateBy(x: 0, y: pivot)
            ctx.rotate(by: sin(time * 2.2) * 0.05)
            ctx.translateBy(x: 0, y: -pivot)
        } else if state == .dizzy {
            ctx.rotate(by: sin(time * 5) * 0.04)
        }
        ctx.scaleBy(x: squashX * (mirrored ? -1 : 1), y: squashY)
        let rect = CGRect(x: -r.width / 2, y: 0, width: r.width, height: r.height)
        if blend < 1 && prevFrame >= 0 {
            let t = blend * blend * (3 - 2 * blend)
            ctx.beginTransparencyLayer(auxiliaryInfo: nil)
            ctx.setAlpha(1 - t)
            ctx.draw(sprite.frame(prevFrame), in: rect)
            ctx.setBlendMode(.plusLighter)
            ctx.setAlpha(t)
            ctx.draw(sprite.frame(currentFrame), in: rect)
            ctx.endTransparencyLayer()
        } else {
            ctx.draw(sprite.frame(currentFrame), in: rect)
        }
        ctx.restoreGState()

        let top = headTop

        if state == .sleep {
            let color = NSColor(red: 0.55, green: 0.25, blue: 0.3, alpha: 1)
            for i in 0..<3 {
                let t = (time * 0.6 + CGFloat(i) / 3).truncatingRemainder(dividingBy: 1)
                NSAttributedString(string: "z", attributes: [
                    .font: NSFont.systemFont(ofSize: 10 + t * 9, weight: .bold),
                    .foregroundColor: color.withAlphaComponent(1 - t),
                ]).draw(at: NSPoint(x: bounds.midX + 10 + t * 16, y: top - 6 + t * 30))
            }
        }

        if heartTimer > 0 {
            let rise = (1.5 - heartTimer) * 20
            NSAttributedString(string: "♥", attributes: [
                .font: NSFont.systemFont(ofSize: 20),
                .foregroundColor: NSColor.systemPink.withAlphaComponent(min(1, heartTimer)),
            ]).draw(at: NSPoint(x: bounds.midX - 44, y: top - 18 + rise))
        }

        if let note, noteTimer > 0 {
            let text = NSAttributedString(string: note, attributes: [
                .font: NSFont.systemFont(ofSize: 11, weight: .semibold),
                .foregroundColor: NSColor.white,
            ])
            let s = text.size()
            let bob = noteTimer.isInfinite ? sin(time * 4) * 1.5 : 0
            let box = NSRect(x: bounds.midX - s.width / 2 - 7, y: min(top + 6, bounds.maxY - s.height - 6) + bob,
                             width: s.width + 14, height: s.height + 4)
            NSColor(white: 0.1, alpha: 0.75 * min(1, noteTimer)).setFill()
            NSBezierPath(roundedRect: box, xRadius: box.height / 2, yRadius: box.height / 2).fill()
            text.draw(at: NSPoint(x: box.minX + 7, y: box.minY + 2))
        }

        if let face, faceTimer > 0, let img = sprite.faces[face] {
            drawBubble(ctx, img, at: NSPoint(x: bounds.midX + 40, y: min(top + 8, bounds.maxY - 30)))
        }
    }

    func drawBubble(_ ctx: CGContext, _ img: CGImage, at c: NSPoint) {
        let pop = faceAge < 0.25 ? 1 + 0.25 * sin(faceAge / 0.25 * .pi) : 1
        let fade = min(1, faceTimer / 0.25)
        let radius: CGFloat = 24 * pop * (0.6 + 0.4 * fade)
        let bob = sin(time * 3) * 1.5
        let center = NSPoint(x: c.x, y: c.y + bob)

        ctx.saveGState()
        ctx.setAlpha(fade)
        ctx.setShadow(offset: CGSize(width: 0, height: -1), blur: 4, color: NSColor(white: 0, alpha: 0.25).cgColor)
        let tail = NSBezierPath()
        tail.move(to: NSPoint(x: center.x - radius * 0.55, y: center.y - radius * 0.6))
        tail.line(to: NSPoint(x: center.x - radius * 1.1, y: center.y - radius * 1.25))
        tail.line(to: NSPoint(x: center.x - radius * 0.1, y: center.y - radius * 0.85))
        tail.close()
        NSColor.white.setFill()
        tail.fill()
        let circle = NSBezierPath(ovalIn: NSRect(x: center.x - radius - 3, y: center.y - radius - 3,
                                                 width: (radius + 3) * 2, height: (radius + 3) * 2))
        circle.fill()
        ctx.restoreGState()

        ctx.saveGState()
        ctx.setAlpha(fade)
        ctx.addEllipse(in: CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2))
        ctx.clip()
        ctx.interpolationQuality = .high
        ctx.draw(img, in: CGRect(x: center.x - radius, y: center.y - radius, width: radius * 2, height: radius * 2))
        ctx.restoreGState()
    }

    override func mouseDown(with event: NSEvent) { controller?.mouseDown() }
    override func mouseDragged(with event: NSEvent) { controller?.mouseDragged() }
    override func mouseUp(with event: NSEvent) { controller?.mouseUp() }

    override func rightMouseDown(with event: NSEvent) {
        guard let app = NSApp.delegate as? AppDelegate else { return }
        controller?.menuOpen = true
        NSMenu.popUpContextMenu(app.makeMenu(for: controller), with: event, for: self)
        controller?.menuOpen = false
    }
}


@MainActor
final class InputWatcher {
    static let shared = InputWatcher()
    private(set) var typing = false
    private(set) var field: NSRect?
    private var lastCheck: CFTimeInterval = 0
    private var lastQuery: CFTimeInterval = 0

    func refresh() {
        let now = CACurrentMediaTime()
        guard now - lastCheck > 0.05 else { return }
        lastCheck = now
        let since = CGEventSource.secondsSinceLastEventType(.combinedSessionState, eventType: .keyDown)
        typing = since < 1.5
        if since < 0.3 && now - lastQuery > 0.5 {
            lastQuery = now
            field = focusedField()
        }
        if since > 10 { field = nil }
    }

    private func focusedField() -> NSRect? {
        guard AXIsProcessTrusted(), let primaryH = NSScreen.screens.first?.frame.height else { return nil }
        let system = AXUIElementCreateSystemWide()
        AXUIElementSetMessagingTimeout(system, 0.1)
        func value(_ el: AXUIElement, _ name: String) -> CFTypeRef? {
            var v: CFTypeRef?
            return AXUIElementCopyAttributeValue(el, name as CFString, &v) == .success ? v : nil
        }
        guard let v = value(system, kAXFocusedUIElementAttribute), CFGetTypeID(v) == AXUIElementGetTypeID() else { return nil }
        let el = v as! AXUIElement
        var pid: pid_t = 0
        AXUIElementGetPid(el, &pid)
        guard pid != getpid(), let pv = value(el, kAXPositionAttribute), let sv = value(el, kAXSizeAttribute) else { return nil }
        var p = CGPoint.zero, size = CGSize.zero
        AXValueGetValue(pv as! AXValue, .cgPoint, &p)
        AXValueGetValue(sv as! AXValue, .cgSize, &size)
        guard size.width > 0, size.height > 0 else { return nil }
        var r = CGRect(origin: p, size: size)
        if size.height > 200 {
            var b: CFTypeRef?
            guard let range = value(el, kAXSelectedTextRangeAttribute),
                  AXUIElementCopyParameterizedAttributeValue(el, kAXBoundsForRangeParameterizedAttribute as CFString, range, &b) == .success,
                  let bounds = b else { return nil }
            var caret = CGRect.zero
            AXValueGetValue(bounds as! AXValue, .cgRect, &caret)
            let line = max(caret.height, 16)
            r = CGRect(x: p.x, y: caret.minY - line, width: size.width, height: caret.height + line * 2)
        }
        return NSRect(x: r.minX, y: primaryH - r.maxY, width: r.width, height: r.height)
    }
}


enum Log {
    static let url = FileManager.default.homeDirectoryForCurrentUser.appendingPathComponent("Library/Logs/PetQuest.log")
    private static let time: DateFormatter = {
        let f = DateFormatter()
        f.dateFormat = "MM-dd HH:mm:ss.SSS"
        return f
    }()

    static func write(_ message: String) {
        let line = "[\(time.string(from: Date()))] \(message)\n"
        let size = (try? FileManager.default.attributesOfItem(atPath: url.path)[.size] as? Int) ?? 0
        if size == 0 || size > 1_000_000 {
            try? line.write(to: url, atomically: true, encoding: .utf8)
        } else if let h = try? FileHandle(forWritingTo: url) {
            h.seekToEndOfFile()
            h.write(Data(line.utf8))
            try? h.close()
        }
    }

    static func windows(at p: NSPoint) -> String {
        guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID) as? [[String: Any]],
              let h = NSScreen.screens.first?.frame.height else { return "?" }
        let me = Int(ProcessInfo.processInfo.processIdentifier)
        return list.compactMap { info -> String? in
            guard info[kCGWindowOwnerPID as String] as? Int != me,
                  let dict = info[kCGWindowBounds as String] as? NSDictionary,
                  let r = CGRect(dictionaryRepresentation: dict as CFDictionary),
                  r.contains(CGPoint(x: p.x, y: h - p.y)) else { return nil }
            let owner = info[kCGWindowOwnerName as String] as? String ?? "?"
            let layer = info[kCGWindowLayer as String] as? Int ?? 0
            let alpha = info[kCGWindowAlpha as String] as? Double ?? 1
            return "\(owner) #\(info[kCGWindowNumber as String] as? Int ?? 0) 층\(layer) 투명도\(String(format: "%.2f", alpha)) 윗변 y=\(Int(h - r.minY))"
        }.joined(separator: " / ")
    }

    static func describe(_ l: Ledge?) -> String {
        guard let l else { return "화면 바닥" }
        return "\(l.owner) #\(l.id) (윗변 y=\(Int(l.top)), x=\(Int(l.rect.minX))~\(Int(l.rect.maxX)))"
    }
}


struct Ledge {
    let id: Int
    let rect: NSRect
    var owner = ""
    var top: CGFloat { rect.maxY }
}

@MainActor
final class WindowScanner {
    static let shared = WindowScanner()
    private(set) var windows: [Ledge] = []
    private var lastScan: CFTimeInterval = 0

    func refresh(force: Bool = false) {
        let now = CACurrentMediaTime()
        guard force || now - lastScan > 0.12 else { return }
        lastScan = now
        guard let list = CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements],
                                                    kCGNullWindowID) as? [[String: Any]],
              let primaryH = NSScreen.screens.first?.frame.height else { return }
        let me = Int(ProcessInfo.processInfo.processIdentifier)
        windows = list.compactMap { info in
            guard info[kCGWindowLayer as String] as? Int == 0,
                  info[kCGWindowOwnerPID as String] as? Int != me,
                  (info[kCGWindowAlpha as String] as? Double ?? 1) > 0.1,
                  let id = info[kCGWindowNumber as String] as? Int,
                  let dict = info[kCGWindowBounds as String] as? NSDictionary,
                  let r = CGRect(dictionaryRepresentation: dict as CFDictionary),
                  r.width >= 160, r.height >= 80
            else { return nil }
            return Ledge(id: id, rect: NSRect(x: r.minX, y: primaryH - r.maxY, width: r.width, height: r.height),
                         owner: info[kCGWindowOwnerName as String] as? String ?? "")
        }
    }

    func ledge(_ id: Int) -> Ledge? { windows.first { $0.id == id } }

    func topVisible(_ l: Ledge, at x: CGFloat) -> Bool {
        let p = NSPoint(x: x, y: l.top - 4)
        for w in windows {
            if w.id == l.id { return true }
            if w.rect.contains(p) { return false }
        }
        return false
    }
}

final class PetWindow: NSWindow {
    override func constrainFrameRect(_ frameRect: NSRect, to screen: NSScreen?) -> NSRect { frameRect }
}


@MainActor
final class PetController {
    let width: CGFloat
    let height: CGFloat
    let window: NSWindow
    let view: PetView
    let scanner = WindowScanner.shared

    var pos: CGPoint
    var vx: CGFloat = 0
    var vy: CGFloat = 0
    var facing: CGFloat = 1
    var stateTimer: CGFloat = 2
    var lastTick = CACurrentMediaTime()
    var thrown = false
    var menuOpen = false {
        didSet { if menuOpen && [.walk, .chase, .goClimb].contains(state) { becomeIdle(for: 1...2) } }
    }

    var ledgeID: Int?
    var ledgeRect: NSRect?
    var climbTarget: (id: Int, x: CGFloat)?
    var launchVY: CGFloat = 560
    var pullFrom: CGFloat = 0
    var pullTo: CGFloat = 0
    var pullT: CGFloat = 0

    var dragOffset: CGPoint = .zero
    var dragMoved = false
    var dragHistory: [(CGPoint, CFTimeInterval)] = []

    let gravity: CGFloat = 1800
    let crashSpeed: CGFloat = 1100
    var underID: Int?
    var underRect: NSRect?
    var underX: CGFloat = 0
    var grabFrom: CGFloat = 0
    var softDrop = false
    var sitDrop: CGFloat = 0
    var sitForced = false
    var crashPlay: CGFloat = 1
    let crashHeight: CGFloat = 300
    var fallTop: CGFloat = 0
    let chaseBoost: CGFloat = 1.4
    var walkSpeed: CGFloat { view.sprite.info.walkSpeed * view.spriteScale }
    var sprite: Sprite { view.sprite }

    let characterID: String
    private var timer: Timer?
    var leaving = false
    var ghost: CGFloat = 1
    var special: SpecialAction?
    var paused = false
    var lastLedgeLog: CFTimeInterval = 0

    init(character: String, sprite: Sprite, feetAt: CGPoint? = nil) {
        characterID = character
        let probe = PetView(frame: .zero, sprite: sprite)
        width = CGFloat(sprite.info.cellWidth) * probe.spriteScale + 40
        height = CGFloat(sprite.info.cellHeight) * probe.spriteScale + probe.baseY + 40

        let screen = NSScreen.main ?? NSScreen.screens[0]
        pos = CGPoint(x: .random(in: screen.visibleFrame.minX...(screen.visibleFrame.maxX - width)),
                      y: screen.visibleFrame.maxY - height)
        if let f = feetAt { pos = CGPoint(x: f.x - width / 2, y: f.y) }

        window = PetWindow(contentRect: NSRect(x: pos.x, y: pos.y, width: width, height: height),
                          styleMask: .borderless, backing: .buffered, defer: false)
        window.isOpaque = false
        window.backgroundColor = .clear
        window.hasShadow = false
        window.level = .floating
        window.collectionBehavior = [.canJoinAllSpaces, .stationary, .fullScreenAuxiliary]

        view = PetView(frame: NSRect(x: 0, y: 0, width: width, height: height), sprite: sprite)
        window.contentView = view
        view.controller = self
        state = .falling
        window.orderFrontRegardless()

        let timer = Timer(timeInterval: 1.0 / 60, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.tick() }
        }
        RunLoop.main.add(timer, forMode: .common)
        self.timer = timer
    }

    func dispose() {
        timer?.invalidate()
        window.orderOut(nil)
    }

    func has(_ tag: String) -> Bool { sprite.info.tags[tag] != nil }
    var idleTag: String {
        if has("IdleFront") { return "IdleFront" }
        return facing > 0 ? "IdleRight" : "IdleLeft"
    }
    func pick(_ tags: String...) -> String { tags.first(where: has) ?? idleTag }

    var wallSide: CGFloat = 0
    var dragTime: CGFloat = 0

    func xTouchingWall(_ side: CGFloat, tag: String, frame: Int = 0) -> CGFloat {
        let b = screen.visibleFrame
        let f = min((sprite.info.tags[tag]?.from ?? 0) + frame, sprite.info.tags[tag]?.to ?? 0)
        let r = view.spriteRect
        if side < 0 { return b.minX - (r.minX + CGFloat(sprite.frameLeft[f]) * view.spriteScale) }
        return b.maxX - (r.minX + CGFloat(sprite.frameRight[f] + 1) * view.spriteScale)
    }

    func pat(for seconds: CGFloat) {
        state = .petted
        stateTimer = seconds
        view.heartTimer = 1.5
        view.showFace("blush", for: seconds)
        vx = 0
        climbTarget = nil
    }

    var screen: NSScreen {
        let center = CGPoint(x: pos.x + width / 2, y: pos.y + height / 2)
        return NSScreen.screens.first { $0.frame.contains(center) } ?? NSScreen.main ?? NSScreen.screens[0]
    }

    var centerX: CGFloat { pos.x + width / 2 }

    let sink: CGFloat = 3
    var screenGround: CGFloat { screen.visibleFrame.minY - view.footY - sink }
    func standY(on top: CGFloat) -> CGFloat { top - view.footY - sink }
    var ground: CGFloat {
        if let r = ledgeRect, state != .hang, state != .pullUp { return standY(on: r.maxY) }
        return screenGround
    }

    var walkRange: ClosedRange<CGFloat> {
        if let r = ledgeRect {
            return (r.minX + 30 - width / 2)...max(r.minX + 30 - width / 2, r.maxX - 30 - width / 2)
        }
        let b = screen.visibleFrame
        return (b.minX - 10)...(b.maxX - width + 10)
    }

    func canHang(_ l: Ledge, at x: CGFloat) -> Bool {
        guard x > l.rect.minX + 30, x < l.rect.maxX - 30 else { return false }
        let p = NSPoint(x: x, y: l.top - 4)
        guard let s = NSScreen.screens.first(where: { $0.frame.contains(p) }),
              l.top - s.visibleFrame.minY > view.characterHeight * 1.2 else { return false }
        return scanner.topVisible(l, at: x)
    }

    func canStand(_ l: Ledge, at x: CGFloat) -> Bool {
        guard canHang(l, at: x),
              let s = NSScreen.screens.first(where: { $0.frame.contains(NSPoint(x: x, y: l.top - 4)) })
        else { return false }
        return l.top + view.characterHeight + 10 < s.visibleFrame.maxY
    }

    var state: PetState {
        get { view.state }
        set { view.state = newValue }
    }

    func enter(_ s: PetState, playing tag: String, extra: CGFloat = 0) {
        state = s
        stateTimer = sprite.length(tag) + extra
    }

    func becomeIdle(for seconds: ClosedRange<CGFloat>) {
        state = .idle
        stateTimer = .random(in: seconds)
    }

    func leaveLedge() {
        ledgeID = nil
        ledgeRect = nil
    }

    func dropOff() {
        leaveLedge()
        thrown = false
        vx = 0; vy = 0
        state = .falling
        view.showFace("surprised", for: 1)
    }

    func chooseNextAction() {
        switch CGFloat.random(in: 0..<1) {
        case ..<0.40:
            state = .walk
            facing = Bool.random() ? 1 : -1
            stateTimer = .random(in: 3...7)
        case ..<0.55:
            if !startClimb() && !startHangUnder() {
                state = .chase
                stateTimer = .random(in: 4...8)
            }
        case ..<0.67:
            state = .chase
            stateTimer = .random(in: 4...8)
        case ..<0.86:
            becomeIdle(for: 2...5)
        default:
            if has("SitDown") { sit() } else if has("LieDown") { lieDown() } else { becomeIdle(for: 2...5) }
        }
    }

    @discardableResult
    func startClimb() -> Bool {
        guard has("Hang") else { return false }
        scanner.refresh(force: true)
        let feet = pos.y + view.footY
        let range = walkRange
        let lo = range.lowerBound + width / 2, hi = range.upperBound + width / 2
        var options: [(Int, CGFloat)] = []
        for l in scanner.windows where l.id != ledgeID && l.top - feet > 80 {
            let a = max(l.rect.minX + 50, lo), b = min(l.rect.maxX - 50, hi)
            guard a < b else { continue }
            let x = min(max(centerX, a), b)
            if canHang(l, at: x) { options.append((l.id, x)) }
        }
        guard let pick = options.randomElement() else { return false }
        climbTarget = (pick.0, pick.1)
        state = .goClimb
        stateTimer = 12
        return true
    }

    func canHangUnder(_ l: Ledge, at x: CGFloat, fromFeet feetY: CGFloat? = nil) -> Bool {
        guard x > l.rect.minX + 40, x < l.rect.maxX - 40 else { return false }
        let p = NSPoint(x: x, y: l.rect.minY + 4)
        for w in scanner.windows {
            if w.id == l.id { break }
            if w.rect.contains(p) { return false }
        }
        guard let feet = feetY else { return true }
        let gap = l.rect.minY - feet
        return gap > view.characterHeight + 15 && gap < view.characterHeight + 400
    }

    @discardableResult
    func startHangUnder() -> Bool {
        guard has("HangGrab"), has("HangUnder") else { return false }
        scanner.refresh(force: true)
        let feet = pos.y + view.footY
        let range = walkRange
        let lo = range.lowerBound + width / 2, hi = range.upperBound + width / 2
        var options: [(Ledge, CGFloat)] = []
        for l in scanner.windows where l.id != ledgeID {
            let a = max(l.rect.minX + 60, lo), b = min(l.rect.maxX - 60, hi)
            guard a < b else { continue }
            let x = min(max(centerX, a), b)
            if canHangUnder(l, at: x, fromFeet: feet) { options.append((l, x)) }
        }
        guard let pick = options.randomElement() else { return false }
        underID = pick.0.id
        underRect = pick.0.rect
        underX = pick.1
        climbTarget = nil
        state = .goUnder
        stateTimer = 12
        return true
    }

    func letGo() {
        underID = nil; underRect = nil
        thrown = false
        softDrop = true
        vx = 0; vy = 0
        state = .falling
    }

    func hangUnderY(edge: CGFloat) -> CGFloat {
        guard let t = sprite.info.tags["HangUnder"] else { return pos.y }
        return edge + 4 - view.topOffset(frame: t.from)
    }

    func hang(on l: Ledge) {
        state = .hang
        ledgeID = l.id
        ledgeRect = l.rect
        vx = 0; vy = 0
        thrown = false
        view.play("Hang")
        pos.y = l.top + 5 - view.topOffset("Hang")
        stateTimer = .random(in: 1.5...3.5)
        view.squashY = 0.95
    }

    func body(at x: CGFloat) -> NSRect { view.spriteRect.offsetBy(dx: x, dy: pos.y) }

    func avoidField(from startX: CGFloat) {
        guard let f = InputWatcher.shared.field, [.idle, .walk, .chase].contains(state) || (state == .special && special?.moves == true) else { return }
        let zone = f.insetBy(dx: -10, dy: -10)
        let now = body(at: pos.x)
        guard zone.intersects(now) else { return }
        let away: CGFloat = now.midX < zone.midX ? -1 : 1
        if !zone.intersects(body(at: startX)) {
            pos.x = startX
            if state == .walk { facing = away } else { becomeIdle(for: 1...2) }
        } else if state != .walk || facing != away {
            state = .walk
            facing = away
            stateTimer = 4
        }
    }

    func tick() {
        let now = CACurrentMediaTime()
        let dt = CGFloat(min(now - lastTick, 1.0 / 20))
        lastTick = now
        guard !paused else { return }
        view.time += dt

        scanner.refresh()
        InputWatcher.shared.refresh()
        let range = walkRange
        let minX = range.lowerBound, maxX = range.upperBound

        if view.heartTimer > 0 { view.heartTimer -= dt }
        if view.faceTimer > 0 { view.faceTimer -= dt; view.faceAge += dt }
        if view.noteTimer > 0 && view.noteTimer.isFinite { view.noteTimer -= dt }
        fallTop = state == .falling ? max(fallTop, pos.y) : pos.y
        if menuOpen && state == .idle { stateTimer = max(stateTimer, 0.5) }

        if let id = ledgeID, state != .falling, state != .dragged {
            let hanging = state == .hang || state == .pullUp
            if let l = scanner.ledge(id), hanging ? canHang(l, at: centerX) : canStand(l, at: centerX) {
                if let old = ledgeRect {
                    let dx = l.rect.minX - old.minX, dy = l.top - old.maxY
                    pos.x += dx; pos.y += dy
                    pullFrom += dy; pullTo += dy
                }
                ledgeRect = l.rect
                if now - lastLedgeLog > 2 {
                    lastLedgeLog = now
                    let front = scanner.windows.prefix { $0.id != l.id }.filter { $0.rect.contains(NSPoint(x: centerX, y: l.top - 4)) }
                    Log.write("\(characterID) 창 위 [\(state)] 발 y=\(Int(pos.y + view.footY)) 가운데 x=\(Int(centerX)) | 서 있는 창: \(Log.describe(l))"
                              + (front.isEmpty ? "" : " | ⚠️ 앞 창에 가려짐: " + front.map { Log.describe($0) }.joined(separator: ", "))
                              + " | 몸 자리에 있는 창들: " + Log.windows(at: NSPoint(x: centerX, y: pos.y + view.footY + 20)))
                }
            } else {
                let l = scanner.ledge(id)
                Log.write("\(characterID) 창에서 떨어짐 [\(state)]: " + (l == nil ? "창이 사라짐 (#\(id))" : "가려지거나 설 자리 없음 \(Log.describe(l))"))
                dropOff()
            }
        }

        if [.goUnder, .grabUnder, .hangUnder].contains(state) {
            if let id = underID, let l = scanner.ledge(id), canHangUnder(l, at: state == .goUnder ? underX : centerX) {
                if let old = underRect {
                    let dx = l.rect.minX - old.minX, dy = l.rect.minY - old.minY
                    underX += dx
                    if state != .goUnder { pos.x += dx; pos.y += dy }
                }
                underRect = l.rect
            } else if state == .hangUnder || (state == .grabUnder && ledgeID == nil && pos.y > ground + 1) {
                letGo()
            } else {
                underID = nil; underRect = nil
                becomeIdle(for: 1...2)
            }
        } else if underID != nil {
            underID = nil; underRect = nil
        }

        let startX = pos.x
        switch state {
        case .idle:
            stateTimer -= dt
            if stateTimer <= 0 { chooseNextAction() }

        case .goUnder:
            guard let r = underRect else { becomeIdle(for: 1...2); break }
            let dx = underX - centerX
            if abs(dx) > 6 {
                facing = dx > 0 ? 1 : -1
                pos.x += facing * walkSpeed * dt
                stateTimer -= dt
                if stateTimer <= 0 { underID = nil; underRect = nil; becomeIdle(for: 1...2) }
            } else if canHangUnder(Ledge(id: underID ?? 0, rect: r), at: centerX, fromFeet: pos.y + view.footY) {
                grabFrom = pos.y
                enter(.grabUnder, playing: "HangGrab")
            } else {
                underID = nil; underRect = nil
                becomeIdle(for: 1...2)
            }

        case .grabUnder:
            guard let r = underRect, let t = sprite.info.tags["HangGrab"] else { letGo(); break }
            let frameTime = CGFloat(t.duration) / 1000
            let elapsed = view.animation == "HangGrab" ? view.animTime : 0
            let riseFrames = 3 + min(3, max(0, (hangUnderY(edge: r.minY) - grabFrom - 150) / 80))
            let rise = min(1, max(0, (elapsed - 11 * frameTime) / (riseFrames * frameTime)))
            if rise > 0 && ledgeID != nil { leaveLedge() }
            let e = rise * rise * (3 - 2 * rise)
            pos.y = grabFrom + (hangUnderY(edge: r.minY) - grabFrom) * e
            stateTimer -= dt
            if stateTimer <= 0 {
                state = .hangUnder
                stateTimer = .random(in: 3...7)
            }

        case .hangUnder:
            if let r = underRect { pos.y = hangUnderY(edge: r.minY) }
            stateTimer -= dt
            if menuOpen { stateTimer = max(stateTimer, 0.5) }
            if stateTimer <= 0 { letGo() }

        case .special:
            if let a = special { a.tick(self, dt, minX...maxX) } else { becomeIdle(for: 1...3) }

        case .walk:
            pos.x += facing * walkSpeed * dt
            let bumpTag = facing < 0 ? "WallBumpLeft" : "WallBumpRight"
            if ledgeID == nil && has(bumpTag) {
                let limit = xTouchingWall(facing, tag: bumpTag)
                if (facing < 0 && pos.x <= limit) || (facing > 0 && pos.x >= limit) {
                    pos.x = limit
                    enter(.wallBump, playing: bumpTag)
                    break
                }
            } else if pos.x < minX || pos.x > maxX {
                if ledgeID != nil && Bool.random() {
                    leaveLedge()
                    vx = facing * walkSpeed * 1.5
                    vy = 300
                    state = .falling
                } else {
                    pos.x = min(max(pos.x, minX), maxX)
                    facing = -facing
                }
            }
            stateTimer -= dt
            if stateTimer <= 0 && state == .walk { chooseNextAction() }

        case .chase:
            let mouseX = NSEvent.mouseLocation.x - width / 2
            let dx = min(max(mouseX, minX), maxX) - pos.x
            if abs(dx) > 8 {
                facing = dx > 0 ? 1 : -1
                pos.x += facing * walkSpeed * chaseBoost * dt
                pos.x = min(max(pos.x, minX), maxX)
                stateTimer -= dt
                if stateTimer <= 0 { chooseNextAction() }
            } else if abs(mouseX - pos.x) <= 8 {
                view.heartTimer = 1.5
                view.showFace("happy")
                becomeIdle(for: 2...3)
            } else {
                becomeIdle(for: 1...2)
            }

        case .goClimb:
            guard let target = climbTarget, let l = scanner.ledge(target.id), canHang(l, at: target.x) else {
                climbTarget = nil
                becomeIdle(for: 1...2)
                break
            }
            let dx = target.x - centerX
            if abs(dx) > 6 {
                facing = dx > 0 ? 1 : -1
                pos.x += facing * walkSpeed * dt
                stateTimer -= dt
                if stateTimer <= 0 { climbTarget = nil; becomeIdle(for: 1...2) }
            } else {
                let reach = l.top + 14 - (pos.y + view.topOffset("JumpUp"))
                launchVY = sqrt(2 * gravity * max(reach, 40))
                climbTarget = nil
                state = .jumpPrep
                stateTimer = has("JumpPrep") ? sprite.length("JumpPrep") : 0.3
            }

        case .petted, .landing:
            stateTimer -= dt
            if stateTimer <= 0 { becomeIdle(for: 1...3) }

        case .dragged:
            dragTime += dt
            if !has("ScruffLift") { view.showFace("wince", for: 0.5) }

        case .jumpPrep:
            stateTimer -= dt
            if stateTimer <= 0 {
                vy = launchVY
                launchVY = 560
                leaveLedge()
                state = .falling
            }

        case .hang:
            stateTimer -= dt
            if stateTimer <= 0, let id = ledgeID, let l = scanner.ledge(id) {
                if canStand(l, at: centerX) {
                    pullFrom = pos.y
                    pullTo = standY(on: l.top)
                    pullT = 0
                    state = .pullUp
                } else {
                    leaveLedge()
                    vx = 0; vy = 0
                    state = .falling
                }
            }

        case .pullUp:
            pullT = min(1, pullT + dt / 0.45)
            let e = pullT * pullT * (3 - 2 * pullT)
            pos.y = pullFrom + (pullTo - pullFrom) * e
            if pullT >= 1 {
                view.squashY = 0.92
                view.squashX = 1.05
                enter(.landing, playing: "JumpLand")
            }

        case .wallBump:
            stateTimer -= dt
            if stateTimer <= 0 {
                facing = -facing
                becomeIdle(for: 1...2)
            }

        case .wallHit:
            pos.y = max(pos.y - 80 * dt, screenGround)
            stateTimer -= dt
            if stateTimer <= 0 {
                vx = -wallSide * 60
                vy = 0
                thrown = false
                state = .falling
            }

        case .crash:
            crashPlay = max(0.8, crashPlay - dt * 1.6)
            if view.animation == "Crash" && view.animTime >= sprite.length("Crash") + 0.12 {
                state = .dizzy
                stateTimer = sprite.info.dizzyHold.map { CGFloat($0) } ?? 1.8
                view.showFace("dizzy", for: stateTimer)
            }

        case .dizzy:
            stateTimer -= dt
            if stateTimer <= 0 {
                enter(.recover, playing: "Recover", extra: 0.1)
                view.showFace("cry", for: 1.4)
            }

        case .recover, .wakeUp:
            stateTimer -= dt
            if stateTimer <= 0 { becomeIdle(for: 1...2) }

        case .sitDown:
            stateTimer -= dt
            if stateTimer <= 0 {
                state = .sitting
                stateTimer = .random(in: 6...15)
            }

        case .sitting:
            stateTimer -= dt
            if menuOpen || sitForced { stateTimer = max(stateTimer, 0.5) }
            if stateTimer <= 0 { standUp() }

        case .sitUp:
            stateTimer -= dt
            if stateTimer <= 0 { becomeIdle(for: 1...3) }

        case .lyingDown:
            stateTimer -= dt
            if stateTimer <= 0 {
                state = .sleep
                stateTimer = .random(in: 10...20)
            }

        case .sleep:
            stateTimer -= dt
            if stateTimer <= 0 { wakeUp() }

        case .falling:
            let prevY = pos.y
            vy -= gravity * dt
            pos.x += vx * dt
            pos.y += vy * dt
            vx *= (1 - 0.5 * dt)
            let b = screen.visibleFrame
            for side: CGFloat in [-1, 1] {
                let tag = side < 0 ? "WallHitLeft" : "WallHitRight"
                guard thrown, has(tag), vx * side > 500 else { continue }
                let limit = xTouchingWall(side, tag: tag, frame: 6)
                let threshold = side < 0 ? max(limit, b.minX - 10) : min(limit, b.maxX - width + 10)
                if (side < 0 && pos.x <= threshold) || (side > 0 && pos.x >= threshold) {
                    pos.x = limit
                    vx = 0; vy = 0
                    wallSide = side
                    view.squashX = 0.85
                    view.squashY = 1.08
                    view.showFace("wince", for: 1)
                    enter(.wallHit, playing: tag)
                    break
                }
            }
            if state == .wallHit { break }
            if pos.x < b.minX - 10 { pos.x = b.minX - 10; vx = abs(vx) * 0.6 }
            if pos.x > b.maxX - width + 10 { pos.x = b.maxX - width + 10; vx = -abs(vx) * 0.6 }
            if pos.y > b.maxY - height { pos.y = b.maxY - height; vy = -abs(vy) * 0.5 }

            if vy > 0 && has("Hang") {
                let top = view.topOffset(view.animation)
                if let l = scanner.windows.first(where: {
                    canHang($0, at: centerX) && prevY + top < $0.top && pos.y + top >= $0.top
                }) {
                    hang(on: l)
                    break
                }
            }

            var floor = screenGround
            var floorLedge: Ledge?
            if vy <= 0 {
                for l in scanner.windows where canStand(l, at: centerX) {
                    let y = standY(on: l.top)
                    if prevY >= y - 0.5 && pos.y <= y && y > floor { floor = y; floorLedge = l }
                }
            }
            if pos.y <= floor {
                Log.write("\(characterID) 착지: \(Log.describe(floorLedge)) | 발 y=\(Int(floor + view.footY)) 가운데 x=\(Int(centerX)) 속도 \(Int(vy))")
                pos.y = floor
                if has("Crash") && ((thrown && vy < -crashSpeed) || fallTop - floor > crashHeight * (softDrop ? 2 : 1)) {
                    softDrop = false
                    crashPlay = min(1.4, max(1.0, -vy / 1200))
                    thrown = false
                    vx = 0; vy = 0
                    view.squashY = 0.85
                    view.squashX = 1.1
                    ledgeID = floorLedge?.id; ledgeRect = floorLedge?.rect
                    enter(.crash, playing: "Crash")
                } else if vy < -350 {
                    view.squashY = 0.8
                    view.squashX = 1.15
                    vy = -vy * 0.4
                    vx *= 0.7
                } else {
                    thrown = false
                    vy = 0
                    vx = 0
                    view.squashY = 0.92
                    view.squashX = 1.05
                    ledgeID = floorLedge?.id; ledgeRect = floorLedge?.rect
                    wallSide = 0
                    softDrop = false
                    enter(.landing, playing: "JumpLand")
                }
            }
        }
        avoidField(from: startX)

        let m = NSEvent.mouseLocation
        let local = NSPoint(x: m.x - pos.x, y: m.y - pos.y)
        let hovering = view.isOverCharacter(local)

        switch state {
        case .walk, .goClimb: view.play(facing > 0 ? "MoveRight" : "MoveLeft")
        case .chase: view.play(facing > 0 ? "MoveRight" : "MoveLeft", speed: chaseBoost)
        case .idle: view.play(idleTag)
        case .special: special?.play(self)
        case .petted: view.play(pick("Pat"))
        case .dragged:
            if has("ScruffLift") {
                view.play(dragTime < sprite.length("ScruffLift") ? "ScruffLift" : "ScruffHold",
                          loop: dragTime >= sprite.length("ScruffLift"))
            } else {
                view.play(pick("Flail"))
            }
        case .wallBump: view.play(facing < 0 ? "WallBumpLeft" : "WallBumpRight", loop: false)
        case .wallHit: view.play(wallSide < 0 ? "WallHitLeft" : "WallHitRight", loop: false)
        case .jumpPrep: view.play(pick("JumpPrep"), loop: false)
        case .falling:
            if wallSide != 0 { view.play(wallSide < 0 ? "WallDropLeft" : "WallDropRight") }
            else if thrown { view.play(vy < -900 ? pick("Brace", "Flail") : pick("Flail")) }
            else if fallTop - pos.y > crashHeight * 0.5 && has("Brace") { view.play("Brace") }
            else { view.play(vy > 0 ? pick("JumpUp") : pick("JumpAir"), loop: false) }
        case .hang: view.play("Hang")
        case .goUnder: view.play(facing < 0 ? "MoveLeft" : "MoveRight")
        case .grabUnder: view.play("HangGrab", loop: false)
        case .hangUnder: view.play("HangUnder")
        case .pullUp: view.play(pick("JumpUp"))
        case .landing: view.play(pick("JumpLand"), loop: false)
        case .crash: view.play("Crash", speed: crashPlay, loop: false)
        case .dizzy: view.play("Dizzy")
        case .recover: view.play("Recover", loop: false)
        case .sitDown: view.play("SitDown", loop: false)
        case .sitting: view.play("SitIdle")
        case .sitUp: view.play("SitUp", loop: false)
        case .lyingDown: view.play("LieDown", loop: false)
        case .sleep: view.play("SleepLie")
        case .wakeUp: view.play("WakeUp", loop: false)
        }
        view.animTime += dt * view.animSpeed
        view.advance(dt)
        view.mirrored = [.lyingDown, .sleep, .wakeUp].contains(state) && facing < 0

        let k = min(1, dt * 10)
        view.squashX += (1 - view.squashX) * k
        view.squashY += (1 - view.squashY) * k
        if abs(1 - view.squashX) < 0.0005 { view.squashX = 1 }
        if abs(1 - view.squashY) < 0.0005 { view.squashY = 1 }
        if state == .sleep {
            let breath = sin(view.time * 1.6)
            view.squashY = 1 + 0.018 * breath
            view.squashX = 1 - 0.006 * breath
        }

        if [.sitDown, .sitting, .sitUp].contains(state) {
            var target: CGFloat = 0
            if ledgeID != nil {
                let depth = sprite.seatDepth * view.spriteScale
                func progress(_ tag: String) -> CGFloat? {
                    view.animation == tag ? min(1, view.animTime / max(sprite.length(tag), 0.01)) : nil
                }
                switch state {
                case .sitDown: target = progress("SitDown").map { depth * $0 } ?? sitDrop
                case .sitUp: target = progress("SitUp").map { depth * (1 - $0) } ?? sitDrop
                default: target = depth
                }
            }
            pos.y -= target - sitDrop
            sitDrop = target
        } else if sitDrop != 0 {
            if state != .dragged && state != .falling { pos.y += sitDrop }
            sitDrop = 0
        }

        view.heightAboveGround = pos.y - ground
        if window.frame.origin != pos { window.setFrameOrigin(pos) }

        let input = InputWatcher.shared
        let over = input.field.map { $0.insetBy(dx: -10, dy: -10).intersects(body(at: pos.x)) } ?? true
        let target: CGFloat = input.typing && over ? 0.25 : 1
        ghost += (target - ghost) * min(1, dt * 8)
        if abs(ghost - target) < 0.01 { ghost = target }
        if !leaving && window.alphaValue != ghost { window.alphaValue = ghost }

        let clickable = hovering && ghost == 1
        if state != .dragged && window.ignoresMouseEvents == clickable {
            window.ignoresMouseEvents = !clickable
        }
        view.redrawIfChanged()
    }


    func mouseDown() {
        let m = NSEvent.mouseLocation
        dragOffset = CGPoint(x: m.x - pos.x, y: m.y - pos.y)
        dragMoved = false
        dragHistory = [(m, CACurrentMediaTime())]
    }

    func mouseDragged() {
        let m = NSEvent.mouseLocation
        if !dragMoved {
            dragMoved = true
            leaveLedge()
            climbTarget = nil
            state = .dragged
            dragTime = 0
            wallSide = 0
            view.showFace("surprised", for: 0.6)
        }
        pos = CGPoint(x: m.x - dragOffset.x, y: m.y - dragOffset.y)
        dragHistory.append((m, CACurrentMediaTime()))
        if dragHistory.count > 6 { dragHistory.removeFirst() }
    }

    func mouseUp() {
        if dragMoved {
            Log.write("\(characterID) 놓음: 발 y=\(Int(pos.y + view.footY)) 머리 y=\(Int(pos.y + view.headTop)) 가운데 x=\(Int(centerX))")
            scanner.refresh(force: true)
            let hands = pos.y + view.headTop
            if has("Hang"), let l = scanner.windows.first(where: { canHang($0, at: centerX) && abs(hands - $0.top) < 30 }) {
                hang(on: l)
                return
            }
            if has("HangUnder"), let l = scanner.windows.first(where: { canHangUnder($0, at: centerX) && abs(hands - $0.rect.minY) < 30 }) {
                underID = l.id; underRect = l.rect; underX = centerX
                vx = 0; vy = 0; thrown = false
                pos.y = hangUnderY(edge: l.rect.minY)
                state = .hangUnder
                stateTimer = .random(in: 3...7)
                return
            }
            if let first = dragHistory.first, let last = dragHistory.last, last.1 - first.1 > 0.001 {
                let t = CGFloat(last.1 - first.1)
                vx = max(-2500, min(2500, (last.0.x - first.0.x) / t))
                vy = max(-2500, min(2500, (last.0.y - first.0.y) / t))
            } else {
                vx = 0; vy = 0
            }
            thrown = true
            state = .falling
        } else if state == .sleep || state == .lyingDown {
            wakeUp()
        } else if state == .sitting {
            standUp()
        } else if state == .hangUnder {
            letGo()
        } else if has("Pat") {
            if canAct { pat(for: sprite.length("Pat")) }
        } else {
            jump()
        }
    }

    var canAct: Bool { [.idle, .walk, .chase, .petted, .landing, .goClimb, .goUnder].contains(state) }

    func jump() {
        guard canAct else { return }
        view.heartTimer = 1.5
        view.showFace("happy")
        vx = 0
        climbTarget = nil
        state = .jumpPrep
        stateTimer = has("JumpPrep") ? sprite.length("JumpPrep") : 0.15
        if !has("JumpPrep") { view.squashY = 0.85; view.squashX = 1.08 }
    }

    func climb() {
        guard canAct else { return }
        if !startClimb() { view.showFace("wince", for: 1.2) }
    }

    func startSpecial(_ a: SpecialAction) {
        guard has(a.tag), canAct || state == .special else { return }
        special = a
        a.start(self)
        view.animTime = 0
    }

    func hangUnderWindow() {
        guard canAct else { return }
        if !startHangUnder() { view.showFace("wince", for: 1.2) }
    }

    func sit(forced: Bool = false) {
        guard canAct, has("SitDown") else { return }
        sitForced = forced
        vx = 0
        climbTarget = nil
        enter(.sitDown, playing: "SitDown")
    }

    func standUp() {
        sitForced = false
        enter(.sitUp, playing: "SitUp")
    }

    func lieDown() {
        guard canAct, has("LieDown") else { return }
        enter(.lyingDown, playing: "LieDown", extra: 0.2)
    }

    func wakeUp() {
        enter(.wakeUp, playing: "WakeUp", extra: 0.2)
        view.showFace("sleepy", for: 1.6)
    }
}


@MainActor
final class AppDelegate: NSObject, NSApplicationDelegate, NSMenuDelegate {
    let builtins: [(id: String, title: String)] = [
        ("main", "main"),
    ]
    var characters: [(id: String, title: String)] {
        builtins + CharacterImporter.savedNames().map { ($0, CharacterImporter.title(of: $0)) }
    }
    var importing = false
    var syncing: Set<String> = []
    var failedSync: [String: Date] = [:]
    var sprites: [String: Sprite] = [:]
    var pets: [PetController] = []
    var statusItem: NSStatusItem!
    weak var menuPet: PetController?

    func sprite(_ id: String) -> Sprite? {
        if let s = sprites[id] { return s }
        sprites = sprites.filter { key, _ in pets.contains { $0.characterID == key } }
        let s = Sprite(name: id)
        sprites[id] = s
        return s
    }

    func applicationDidFinishLaunching(_ notification: Notification) {
        DropRing.shared.pets = { [weak self] in self?.pets ?? [] }
        DropRing.shared.start()
        #if CAT_ACTIONS
        registerCatActions()
        #endif
        #if CAT_INTERACTIONS
        registerCatInteractions()
        #endif
        #if CAT_BALL
        registerCatBall()
        #endif
        if !UserDefaults.standard.bool(forKey: "askedAccessibility") {
            UserDefaults.standard.set(true, forKey: "askedAccessibility")
            _ = AXIsProcessTrustedWithOptions([kAXTrustedCheckOptionPrompt.takeUnretainedValue(): true] as CFDictionary)
        }
        CharacterImporter.removeOldDLCCopies()
        guard let main = sprite("main") else { fatalError("Resources/main.png, main.json을 찾을 수 없음 — build.sh로 빌드했는지 확인") }
        pets.append(PetController(character: "main", sprite: main))

        statusItem = NSStatusBar.system.statusItem(withLength: NSStatusItem.variableLength)
        statusItem.button?.title = "🎧"
        let menu = NSMenu()
        menu.delegate = self
        statusItem.menu = menu

        try? FileManager.default.createDirectory(at: CharacterImporter.folder, withIntermediateDirectories: true)
        syncFolder()
        Timer.scheduledTimer(withTimeInterval: 3, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.syncFolder() }
        }
    }

    func updateBusy() {
        statusItem.button?.title = importing || !syncing.isEmpty ? "🎧⏳" : "🎧"
    }

    func syncFolder() {
        for src in CharacterImporter.pendingSources()
        where !syncing.contains(src.name) && failedSync[src.name] != src.modified
            && !builtins.contains(where: { $0.id == src.name || $0.title == src.name }) {
            let name = src.name, url = src.url, modified = src.modified
            syncing.insert(name)
            updateBusy()
            DispatchQueue.global(qos: .utility).async {
                let error: Error?
                do { try CharacterImporter.importFile(url, as: name, into: url.deletingLastPathComponent()); error = nil } catch let e { error = e }
                DispatchQueue.main.async {
                    MainActor.assumeIsolated {
                        self.syncing.remove(name)
                        if error != nil { self.failedSync[name] = modified } else { self.failedSync[name] = nil }
                        self.finishImport(name, error: error, fromFolder: true)
                    }
                }
            }
        }
    }

    func menuNeedsUpdate(_ menu: NSMenu) {
        menu.removeAllItems()
        fill(menu, for: nil)
    }

    func makeMenu(for pet: PetController?) -> NSMenu {
        let menu = NSMenu()
        fill(menu, for: pet)
        return menu
    }

    func fill(_ menu: NSMenu, for pet: PetController?) {
        menuPet = pet
        menu.addItem(withTitle: L("점프!"), action: #selector(jumpAll), keyEquivalent: "j").target = self
        if (pet.map { [$0] } ?? pets).contains(where: { $0.has("LieDown") }) {
            menu.addItem(withTitle: L("재우기"), action: #selector(sleepAll), keyEquivalent: "s").target = self
        }
        let group = pet.map { [$0] } ?? pets
        if group.contains(where: { $0.has("SitDown") }) {
            let seated = group.allSatisfy { [.sitDown, .sitting].contains($0.state) }
            menu.addItem(withTitle: seated ? L("일어나기") : L("앉기"), action: #selector(sitAll), keyEquivalent: "d").target = self
        }
        if group.contains(where: { $0.has("Hang") }) {
            menu.addItem(withTitle: L("창 올라가기"), action: #selector(climbAll), keyEquivalent: "c").target = self
        }
        if group.contains(where: { $0.has("HangUnder") }) {
            menu.addItem(withTitle: L("창에 매달리기"), action: #selector(hangUnderAll), keyEquivalent: "g").target = self
        }
        for (i, a) in specialActions.enumerated() where group.contains(where: { $0.has(a.tag) }) {
            let item = menu.addItem(withTitle: L(a.title), action: #selector(runSpecial(_:)), keyEquivalent: "")
            item.target = self
            item.tag = i
        }
        extraMenuItems.forEach { $0(menu, pet) }
        menu.addItem(.separator())

        let change = NSMenu()
        let current = Set((pet.map { [$0] } ?? pets).map(\.characterID))
        for c in characters {
            let item = change.addItem(withTitle: c.title, action: #selector(changeCharacter(_:)), keyEquivalent: "")
            item.target = self
            item.representedObject = c.id
            item.state = current.contains(c.id) ? .on : .off
        }
        menu.addItem(withTitle: pet == nil ? L("모두 캐릭터 변경") : L("캐릭터 변경"), action: nil, keyEquivalent: "").submenu = change

        let add = NSMenu()
        for c in characters {
            let item = add.addItem(withTitle: c.title, action: #selector(addPet(_:)), keyEquivalent: "")
            item.target = self
            item.representedObject = c.id
        }
        menu.addItem(withTitle: L("친구 추가"), action: nil, keyEquivalent: "").submenu = add
        if pet != nil {
            let away = NSMenu()
            away.addItem(withTitle: L("이 캐릭터만 들어가기"), action: #selector(putAway), keyEquivalent: "w").target = self
            if pets.count > 1 {
                away.addItem(withTitle: L("이 캐릭터 빼고 다 들어가기"), action: #selector(putAwayOthers), keyEquivalent: "").target = self
            }
            menu.addItem(withTitle: L("들어가기"), action: nil, keyEquivalent: "").submenu = away
        } else if pets.count > 1 {
            menu.addItem(withTitle: L("친구들 들어가기"), action: #selector(putAway), keyEquivalent: "w").target = self
        }

        let mine = NSMenu()
        mine.addItem(withTitle: importing ? L("가져오는 중…") : L("가져오기…"), action: importing ? nil : #selector(importCharacter),
                     keyEquivalent: "").target = self
        let saved = CharacterImporter.savedNames()
        if !saved.isEmpty {
            let remove = NSMenu()
            for name in saved {
                let item = remove.addItem(withTitle: CharacterImporter.title(of: name), action: #selector(removeCharacter(_:)), keyEquivalent: "")
                item.target = self
                item.representedObject = name
            }
            mine.addItem(withTitle: L("지우기"), action: nil, keyEquivalent: "").submenu = remove
        }
        mine.addItem(withTitle: L("캐릭터 폴더 열기"), action: #selector(openCharacterFolder), keyEquivalent: "").target = self
        menu.addItem(withTitle: L("내 캐릭터"), action: nil, keyEquivalent: "").submenu = mine

        menu.addItem(.separator())
        let languages = NSMenu()
        for lang in Lang.allCases {
            let item = languages.addItem(withTitle: lang.name, action: #selector(setLanguage(_:)), keyEquivalent: "")
            item.target = self
            item.tag = lang.rawValue
            item.state = lang == Lang.current ? .on : .off
        }
        menu.addItem(withTitle: "🌐 " + L("언어"), action: nil, keyEquivalent: "").submenu = languages
        menu.addItem(withTitle: L("종료"), action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
    }

    var targets: [PetController] { menuPet.map { [$0] } ?? pets }

    @objc func setLanguage(_ sender: NSMenuItem) { Lang.current = Lang(rawValue: sender.tag) ?? .en }
    @objc func jumpAll() { targets.forEach { $0.jump() } }
    @objc func sleepAll() { targets.forEach { $0.lieDown() } }
    @objc func climbAll() { targets.forEach { $0.climb() } }
    @objc func hangUnderAll() { targets.forEach { $0.hangUnderWindow() } }
    @objc func runSpecial(_ sender: NSMenuItem) {
        let a = specialActions[sender.tag]
        targets.forEach { $0.startSpecial(a) }
    }
    @objc func sitAll() {
        let seated = targets.allSatisfy { [.sitDown, .sitting].contains($0.state) }
        for p in targets {
            if seated { if p.state == .sitting { p.standUp() } } else { p.sit(forced: true) }
        }
    }

    @objc func putAway() { send(away: menuPet.map { [$0] } ?? Array(pets.dropFirst())) }

    @objc func putAwayOthers() {
        guard let keep = menuPet ?? pets.first else { return }
        send(away: pets.filter { $0 !== keep })
    }

    func send(away leaving: [PetController]) {
        pets.removeAll { p in leaving.contains { $0 === p } }
        for pet in leaving {
            pet.leaving = true
            NSAnimationContext.runAnimationGroup({ ctx in
                ctx.duration = 0.25
                pet.window.animator().alphaValue = 0
            }, completionHandler: { MainActor.assumeIsolated { pet.dispose() } })
        }
    }

    @objc func addPet(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String, let s = sprite(id) else { return }
        pets.append(PetController(character: id, sprite: s))
    }

    @objc func changeCharacter(_ sender: NSMenuItem) {
        guard let id = sender.representedObject as? String, let s = sprite(id) else { return }
        for old in targets where old.characterID != id {
            let new = PetController(character: id, sprite: s, feetAt: CGPoint(x: old.centerX, y: old.pos.y))
            new.facing = old.facing
            new.view.squashY = 1.2
            new.view.squashX = 0.85
            new.view.heartTimer = 1.5
            old.dispose()
            if let i = pets.firstIndex(where: { $0 === old }) { pets[i] = new }
        }
    }


    func alert(_ title: String, _ text: String) {
        NSApp.activate(ignoringOtherApps: true)
        let a = NSAlert()
        a.messageText = title
        a.informativeText = text
        a.runModal()
    }

    @objc func importCharacter() {
        NSApp.activate(ignoringOtherApps: true)
        let panel = NSOpenPanel()
        panel.title = L("캐릭터 가져오기")
        panel.message = L("Aseprite 파일, 또는 Aseprite에서 내보낸 스프라이트 시트의 .json을 골라 주세요.\n필요한 태그: Walk_Left, Walk_Right, Front_Idle, Fall_Down")
        panel.allowedContentTypes = [UTType(filenameExtension: "aseprite"), UTType(filenameExtension: "ase"), .json].compactMap { $0 }
        guard panel.runModal() == .OK, let url = panel.url else { return }

        let ask = NSAlert()
        ask.messageText = L("캐릭터 이름")
        ask.informativeText = L("메뉴에 보일 이름을 적어 주세요.")
        let field = NSTextField(frame: NSRect(x: 0, y: 0, width: 240, height: 24))
        field.stringValue = url.deletingPathExtension().lastPathComponent
        ask.accessoryView = field
        ask.addButton(withTitle: L("가져오기"))
        ask.addButton(withTitle: L("취소"))
        ask.window.initialFirstResponder = field
        guard ask.runModal() == .alertFirstButtonReturn else { return }
        var base = field.stringValue.components(separatedBy: CharacterSet(charactersIn: "/:\\")).joined()
            .trimmingCharacters(in: .whitespaces)
        while base.hasPrefix(".") { base.removeFirst() }
        if base.isEmpty { base = L("캐릭터") }
        var name = base, n = 2
        while characters.contains(where: { $0.id == name || $0.title == name }) { name = "\(base) \(n)"; n += 1 }

        importing = true
        updateBusy()
        DispatchQueue.global(qos: .userInitiated).async {
            let error: Error?
            do { try CharacterImporter.importFile(url, as: name); error = nil } catch let e { error = e }
            DispatchQueue.main.async {
                MainActor.assumeIsolated { self.finishImport(name, error: error) }
            }
        }
    }

    func finishImport(_ name: String, error: Error?, fromFolder: Bool = false) {
        if !fromFolder { importing = false }
        updateBusy()
        if let error {
            CharacterImporter.remove(name)
            alert(L("'{}' 캐릭터를 가져오지 못했어요", name), error.localizedDescription)
            return
        }
        sprites[name] = nil
        guard let s = sprite(name) else { alert(L("'{}' 캐릭터를 가져오지 못했어요", name), L("변환한 파일을 읽지 못했어요.")); return }
        let old = pets.filter { $0.characterID == name }
        if old.isEmpty { pets.append(PetController(character: name, sprite: s)) }
        for o in old {
            let new = PetController(character: name, sprite: s, feetAt: CGPoint(x: o.centerX, y: o.pos.y))
            new.facing = o.facing
            o.dispose()
            if let i = pets.firstIndex(where: { $0 === o }) { pets[i] = new }
        }
    }

    @objc func removeCharacter(_ sender: NSMenuItem) {
        guard let name = sender.representedObject as? String else { return }
        NSApp.activate(ignoringOtherApps: true)
        let ask = NSAlert()
        ask.messageText = L("'{}' 캐릭터를 지울까요?", CharacterImporter.title(of: name))
        ask.informativeText = L("캐릭터 폴더에 넣어 둔 원본(.aseprite)도 같이 지워져요. 다른 곳에 있던 원본은 그대로 남아요.")
        ask.addButton(withTitle: L("지우기"))
        ask.addButton(withTitle: L("취소"))
        guard ask.runModal() == .alertFirstButtonReturn else { return }
        for pet in pets where pet.characterID == name { pet.dispose() }
        pets.removeAll { $0.characterID == name }
        sprites[name] = nil
        CharacterImporter.remove(name, withSource: true)
        if pets.isEmpty, let s = sprite("main") { pets.append(PetController(character: "main", sprite: s)) }
    }

    @objc func openCharacterFolder() {
        try? FileManager.default.createDirectory(at: CharacterImporter.folder, withIntermediateDirectories: true)
        NSWorkspace.shared.open(CharacterImporter.folder)
    }
}

MainActor.assumeIsolated {
    let app = NSApplication.shared
    let delegate = AppDelegate()
    app.delegate = delegate
    app.setActivationPolicy(.accessory)
    app.run()
}
