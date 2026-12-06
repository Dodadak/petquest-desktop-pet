import AppKit
import AVFoundation
import CoreImage
import ImageIO
import UniformTypeIdentifiers
import Vision

struct ConvertOption {
    let title: String
    let run: (URL) throws -> URL
}

struct ConvertError: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

enum Converter {
    static let imageExts: Set<String> = ["png", "jpg", "jpeg", "heic", "heif", "webp", "gif", "tif", "tiff", "bmp"]
    static let videoExts: Set<String> = ["mp4", "mov", "m4v"]
    static let docExts: Set<String> = ["txt", "md", "rtf", "rtfd", "html", "htm", "doc", "docx", "odt"]
    static let scoreExts: Set<String> = ["mscz", "mscx"]
    static let imageOutputs: [(String, UTType, Bool)] = [
        ("PNG", .png, false), ("JPG", .jpeg, true), ("HEIC", .heic, false),
        ("GIF", .gif, false), ("TIFF", .tiff, false), ("BMP", .bmp, true),
    ]

    static func options(for url: URL) -> [ConvertOption] {
        let ext = url.pathExtension.lowercased()
        if imageExts.contains(ext) {
            let own: Set<String> = ext == "jpeg" ? ["jpg"] : ext == "tif" ? ["tiff"] : ext == "heif" ? ["heic"] : [ext]
            var list = imageOutputs.filter { !own.contains($0.0.lowercased()) }.map { name, type, flat in
                ConvertOption(title: name) { try convertImage($0, to: type, ext: name.lowercased(), flatten: flat) }
            }
            list.append(ConvertOption(title: "PDF", run: imageToPDF))
            if #available(macOS 14, *) { list.append(ConvertOption(title: "누끼", run: removeBackground)) }
            return list
        }
        if videoExts.contains(ext) { return [ConvertOption(title: "GIF", run: videoToGIF)] }
        if docExts.contains(ext) { return [ConvertOption(title: "PDF", run: documentToPDF)] }
        if scoreExts.contains(ext), museScore != nil { return [ConvertOption(title: "PDF", run: scoreToPDF)] }
        return []
    }

    static func output(for src: URL, ext: String, suffix: String = "") -> URL {
        let base = src.deletingPathExtension().lastPathComponent + suffix
        var dir = src.deletingLastPathComponent()
        if !FileManager.default.isWritableFile(atPath: dir.path) {
            dir = FileManager.default.urls(for: .downloadsDirectory, in: .userDomainMask)[0]
        }
        var url = dir.appendingPathComponent("\(base).\(ext)")
        var n = 1
        while FileManager.default.fileExists(atPath: url.path) {
            url = dir.appendingPathComponent("\(base) (\(n)).\(ext)")
            n += 1
        }
        return url
    }

    static func loadImage(_ url: URL) throws -> CGImage {
        guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
              let props = CGImageSourceCopyPropertiesAtIndex(src, 0, nil) as? [CFString: Any] else {
            throw ConvertError("이미지를 읽지 못했어요.")
        }
        let w = props[kCGImagePropertyPixelWidth] as? Int ?? 0
        let h = props[kCGImagePropertyPixelHeight] as? Int ?? 0
        let opts: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: max(w, h, 1),
        ]
        guard let img = CGImageSourceCreateThumbnailAtIndex(src, 0, opts as CFDictionary) else {
            throw ConvertError("이미지를 읽지 못했어요.")
        }
        return img
    }

    static func flattened(_ img: CGImage) -> CGImage {
        guard let ctx = CGContext(data: nil, width: img.width, height: img.height, bitsPerComponent: 8, bytesPerRow: 0,
                                  space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.noneSkipLast.rawValue) else { return img }
        ctx.setFillColor(.white)
        ctx.fill(CGRect(x: 0, y: 0, width: img.width, height: img.height))
        ctx.draw(img, in: CGRect(x: 0, y: 0, width: img.width, height: img.height))
        return ctx.makeImage() ?? img
    }

    static func write(_ img: CGImage, to out: URL, type: UTType) throws {
        let data = NSMutableData()
        guard let dest = CGImageDestinationCreateWithData(data, type.identifier as CFString, 1, nil) else {
            throw ConvertError("\(type.preferredFilenameExtension ?? "") 파일을 만들 수 없어요.")
        }
        CGImageDestinationAddImage(dest, img, [kCGImageDestinationLossyCompressionQuality: 0.92] as CFDictionary)
        guard CGImageDestinationFinalize(dest) else { throw ConvertError("이 이미지는 너무 커서 바꿀 수 없어요.") }
        try data.write(to: out)
    }

    static func convertImage(_ src: URL, to type: UTType, ext: String, flatten: Bool) throws -> URL {
        let img = try loadImage(src)
        let out = output(for: src, ext: ext)
        try write(flatten ? flattened(img) : img, to: out, type: type)
        return out
    }

    static func imageToPDF(_ src: URL) throws -> URL {
        let img = try loadImage(src)
        let out = output(for: src, ext: "pdf")
        var box = CGRect(x: 0, y: 0, width: img.width, height: img.height)
        guard let ctx = CGContext(out as CFURL, mediaBox: &box, nil) else { throw ConvertError("PDF를 만들 수 없어요.") }
        ctx.beginPDFPage(nil)
        ctx.draw(img, in: box)
        ctx.endPDFPage()
        ctx.closePDF()
        return out
    }

    @available(macOS 14, *)
    static func removeBackground(_ src: URL) throws -> URL {
        let img = try loadImage(src)
        let request = VNGenerateForegroundInstanceMaskRequest()
        let handler = VNImageRequestHandler(cgImage: img)
        try handler.perform([request])
        guard let result = request.results?.first, !result.allInstances.isEmpty else {
            throw ConvertError("사진에서 사람이나 물건을 찾지 못했어요.")
        }
        let buffer = try result.generateMaskedImage(ofInstances: result.allInstances, from: handler, croppedToInstancesExtent: false)
        let ci = CIImage(cvPixelBuffer: buffer)
        guard let cut = CIContext().createCGImage(ci, from: ci.extent) else { throw ConvertError("누끼를 만들지 못했어요.") }
        let out = output(for: src, ext: "png", suffix: "_누끼")
        try write(cut, to: out, type: .png)
        return out
    }

    static let gifSeconds = 10.0
    static let gifFPS = 10.0

    static func videoToGIF(_ src: URL) throws -> URL {
        let asset = AVURLAsset(url: src)
        let length = min(CMTimeGetSeconds(asset.duration), gifSeconds)
        guard length > 0 else { throw ConvertError("동영상을 읽지 못했어요.") }
        let gen = AVAssetImageGenerator(asset: asset)
        gen.appliesPreferredTrackTransform = true
        gen.maximumSize = CGSize(width: 480, height: 480)
        let tolerance = CMTime(seconds: 0.5 / gifFPS, preferredTimescale: 600)
        gen.requestedTimeToleranceBefore = tolerance
        gen.requestedTimeToleranceAfter = tolerance

        let count = max(1, Int(length * gifFPS))
        let out = output(for: src, ext: "gif")
        let data = NSMutableData()
        guard let dest = CGImageDestinationCreateWithData(data, UTType.gif.identifier as CFString, count, nil) else {
            throw ConvertError("GIF를 만들 수 없어요.")
        }
        CGImageDestinationSetProperties(dest, [kCGImagePropertyGIFDictionary: [kCGImagePropertyGIFLoopCount: 0]] as CFDictionary)
        let frameProps = [kCGImagePropertyGIFDictionary: [kCGImagePropertyGIFDelayTime: 1 / gifFPS]] as CFDictionary
        for i in 0..<count {
            let t = CMTime(seconds: Double(i) / gifFPS, preferredTimescale: 600)
            guard let frame = try? gen.copyCGImage(at: t, actualTime: nil) else { continue }
            CGImageDestinationAddImage(dest, frame, frameProps)
        }
        guard CGImageDestinationFinalize(dest) else { throw ConvertError("GIF를 저장하지 못했어요.") }
        try data.write(to: out)
        return out
    }

    static func documentToPDF(_ src: URL) throws -> URL {
        let ext = src.pathExtension.lowercased()
        var opts: [NSAttributedString.DocumentReadingOptionKey: Any] = [:]
        if ext == "txt" || ext == "md" {
            opts[.documentType] = NSAttributedString.DocumentType.plain
            opts[.characterEncoding] = String.Encoding.utf8.rawValue
        }
        let text: NSAttributedString
        do {
            text = try NSAttributedString(url: src, options: opts, documentAttributes: nil)
        } catch {
            throw ConvertError("문서를 읽지 못했어요.")
        }
        let out = output(for: src, ext: "pdf")
        let paper = NSSize(width: 595, height: 842)
        let margin: CGFloat = 50

        let view = NSTextView(frame: NSRect(x: 0, y: 0, width: paper.width - margin * 2, height: 10))
        view.appearance = NSAppearance(named: .aqua)
        view.textContainer?.widthTracksTextView = true
        view.isVerticallyResizable = true
        view.textStorage?.setAttributedString(text)
        if let lm = view.layoutManager, let tc = view.textContainer {
            lm.ensureLayout(for: tc)
            view.setFrameSize(NSSize(width: view.frame.width, height: max(lm.usedRect(for: tc).height, 10)))
        }

        let info = NSPrintInfo(dictionary: [.jobSavingURL: out])
        info.jobDisposition = .save
        info.paperSize = paper
        info.topMargin = margin; info.bottomMargin = margin
        info.leftMargin = margin; info.rightMargin = margin
        info.horizontalPagination = .fit
        info.verticalPagination = .automatic
        info.isVerticallyCentered = false
        let op = NSPrintOperation(view: view, printInfo: info)
        op.showsPrintPanel = false
        op.showsProgressPanel = false
        guard op.run(), FileManager.default.fileExists(atPath: out.path) else { throw ConvertError("PDF를 저장하지 못했어요.") }
        return out
    }

    static var museScore: URL? {
        let homes = ["/Applications", NSHomeDirectory() + "/Applications"]
        let apps = ["MuseScore 4.app", "MuseScore 3.app", "MuseScore Studio.app", "MuseScore.app"]
        for h in homes {
            for a in apps {
                let u = URL(fileURLWithPath: "\(h)/\(a)/Contents/MacOS/mscore")
                if FileManager.default.isExecutableFile(atPath: u.path) { return u }
            }
        }
        return nil
    }

    static func scoreToPDF(_ src: URL) throws -> URL {
        guard let exe = museScore else { throw ConvertError("MuseScore가 설치되어 있지 않아요.") }
        let out = output(for: src, ext: "pdf")
        let p = Process()
        p.executableURL = exe
        p.arguments = ["-o", out.path, src.path]
        p.standardOutput = FileHandle.nullDevice
        p.standardError = FileHandle.nullDevice
        try p.run()
        p.waitUntilExit()
        guard p.terminationStatus == 0, FileManager.default.fileExists(atPath: out.path) else {
            throw ConvertError("MuseScore가 PDF를 만들지 못했어요.")
        }
        return out
    }

    static let mainThreadOnly: Set<String> = ["txt", "md", "rtf", "rtfd", "html", "htm", "doc", "docx", "odt"]

    @MainActor
    static func run(_ files: [URL], option title: String, pet: PetController?) {
        let jobs = files.compactMap { url in options(for: url).first { $0.title == title }.map { (url, $0) } }
        guard !jobs.isEmpty else { return }
        pet?.view.showNote("변환 중…", for: .infinity)
        pet?.menuOpen = true

        func finish(_ results: [Result<URL, Error>]) {
            pet?.menuOpen = false
            let done = results.compactMap { try? $0.get() }
            for case .failure(let e) in results { Log.write("변환 실패: \(e.localizedDescription)") }
            if done.isEmpty {
                let reason = results.first.flatMap { r -> String? in if case .failure(let e) = r { return e.localizedDescription }; return nil }
                pet?.view.showNote(reason ?? "변환 실패", for: 4)
            } else {
                pet?.view.showNote(nil, for: 0)
                pet?.view.heartTimer = 1.5
                NSWorkspace.shared.activateFileViewerSelecting(done)
            }
        }

        let onMain = jobs.filter { mainThreadOnly.contains($0.0.pathExtension.lowercased()) }
        let background = jobs.filter { !mainThreadOnly.contains($0.0.pathExtension.lowercased()) }
        var results = onMain.map { job in Result { try job.1.run(job.0) } }
        if background.isEmpty { finish(results); return }
        let work = background.map { ($0.0, $0.1.run) }
        DispatchQueue.global(qos: .userInitiated).async {
            let more = work.map { url, run in Result { try run(url) } }
            DispatchQueue.main.async {
                MainActor.assumeIsolated {
                    results += more
                    finish(results)
                }
            }
        }
    }
}


@MainActor
final class DropRing {
    static let shared = DropRing()
    var pets: () -> [PetController] = { [] }

    private var timer: Timer?
    private var pressCount: Int?
    private var handledCount: Int?
    private var panel: NSPanel?
    private var view: RingView?
    private weak var pet: PetController?

    func start() {
        let t = Timer(timeInterval: 1.0 / 30, repeats: true) { [weak self] _ in
            MainActor.assumeIsolated { self?.poll() }
        }
        RunLoop.main.add(t, forMode: .common)
        timer = t
    }

    private func poll() {
        guard NSEvent.pressedMouseButtons & 1 != 0 else {
            pressCount = nil
            handledCount = nil
            if panel != nil { hide() }
            return
        }
        let board = NSPasteboard(name: .drag)
        guard let start = pressCount else { pressCount = board.changeCount; return }
        guard panel == nil, board.changeCount != start, board.changeCount != handledCount else { return }

        let m = NSEvent.mouseLocation
        guard let pet = pets().first(where: { !$0.leaving && $0.body(at: $0.pos.x).insetBy(dx: -40, dy: -40).contains(m) }) else { return }
        handledCount = board.changeCount
        let urls = board.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        guard let first = urls.first else { return }
        let titles = Converter.options(for: first).map(\.title)
        guard !titles.isEmpty else {
            pet.view.showNote("바꿀 수 없는 파일이에요", for: 2)
            return
        }
        show(around: pet, titles: titles)
    }

    private func show(around pet: PetController, titles: [String]) {
        let size: CGFloat = 300
        let body = pet.body(at: pet.pos.x)
        var frame = NSRect(x: body.midX - size / 2, y: body.midY - size / 2, width: size, height: size)
        let bounds = pet.screen.frame
        frame.origin.x = min(max(frame.minX, bounds.minX), bounds.maxX - size)
        frame.origin.y = min(max(frame.minY, bounds.minY), bounds.maxY - size)

        let panel = NSPanel(contentRect: frame, styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = false
        panel.level = .popUpMenu
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary]
        let view = RingView(frame: NSRect(origin: .zero, size: frame.size), titles: titles)
        view.onDrop = { [weak self] files, title in
            guard let self else { return }
            let pet = self.pet
            self.hide()
            if let title { Converter.run(files, option: title, pet: pet) }
        }
        view.onLeave = { [weak self] in self?.hide() }
        panel.contentView = view
        panel.orderFrontRegardless()
        self.panel = panel
        self.view = view
        self.pet = pet
        pet.menuOpen = true
    }

    private func hide() {
        panel?.orderOut(nil)
        panel = nil
        view = nil
        pet?.menuOpen = false
        pet = nil
    }
}


final class RingView: NSView {
    let titles: [String]
    var selected: Int?
    var onDrop: (([URL], String?) -> Void)?
    var onLeave: (() -> Void)?
    let inner: CGFloat = 52
    let outer: CGFloat = 148
    var appear: CGFloat = 0
    private var animTimer: Timer?

    init(frame: NSRect, titles: [String]) {
        self.titles = titles
        super.init(frame: frame)
        registerForDraggedTypes([.fileURL])
        animTimer = Timer.scheduledTimer(withTimeInterval: 1.0 / 60, repeats: true) { [weak self] t in
            guard let self else { t.invalidate(); return }
            self.appear = min(1, self.appear + 1.0 / 8)
            self.needsDisplay = true
            if self.appear >= 1 { t.invalidate() }
        }
    }

    required init?(coder: NSCoder) { fatalError() }

    var center: NSPoint { NSPoint(x: bounds.midX, y: bounds.midY) }
    var slotRadius: CGFloat { (inner + outer) / 2 }

    func angle(of i: Int) -> CGFloat { .pi / 2 - CGFloat(i) / CGFloat(titles.count) * 2 * .pi }

    func slot(at p: NSPoint) -> Int? {
        let dx = p.x - center.x, dy = p.y - center.y
        let d = hypot(dx, dy)
        guard d >= inner, d <= outer + 4 else { return nil }
        let step = 2 * CGFloat.pi / CGFloat(titles.count)
        var a = CGFloat.pi / 2 - atan2(dy, dx)
        a = (a + step / 2).truncatingRemainder(dividingBy: 2 * .pi)
        if a < 0 { a += 2 * .pi }
        return Int(a / step) % titles.count
    }

    override func draw(_ dirtyRect: NSRect) {
        guard let ctx = NSGraphicsContext.current?.cgContext else { return }
        let ease = 1 - pow(1 - appear, 3)
        ctx.saveGState()
        ctx.translateBy(x: center.x, y: center.y)
        ctx.scaleBy(x: 0.7 + 0.3 * ease, y: 0.7 + 0.3 * ease)
        ctx.setAlpha(ease)

        let ring = NSBezierPath(ovalIn: NSRect(x: -outer, y: -outer, width: outer * 2, height: outer * 2))
        ring.append(NSBezierPath(ovalIn: NSRect(x: -inner, y: -inner, width: inner * 2, height: inner * 2)).reversed)
        NSColor(white: 0.08, alpha: 0.55).setFill()
        ring.fill()
        NSColor(white: 1, alpha: 0.02).setFill()
        NSBezierPath(ovalIn: NSRect(x: -inner, y: -inner, width: inner * 2, height: inner * 2)).fill()

        let r: CGFloat = titles.count > 6 ? 30 : 34
        for (i, title) in titles.enumerated() {
            let a = angle(of: i)
            let p = NSPoint(x: cos(a) * slotRadius, y: sin(a) * slotRadius)
            let on = i == selected
            let rr = on ? r + 5 : r
            (on ? NSColor.systemPink : NSColor(white: 1, alpha: 0.92)).setFill()
            NSBezierPath(ovalIn: NSRect(x: p.x - rr, y: p.y - rr, width: rr * 2, height: rr * 2)).fill()
            let text = NSAttributedString(string: title, attributes: [
                .font: NSFont.systemFont(ofSize: title.count > 3 ? 12 : 14, weight: .bold),
                .foregroundColor: on ? NSColor.white : NSColor(white: 0.15, alpha: 1),
            ])
            let s = text.size()
            text.draw(at: NSPoint(x: p.x - s.width / 2, y: p.y - s.height / 2))
        }
        ctx.restoreGState()
    }

    private func update(_ sender: NSDraggingInfo) {
        let s = slot(at: convert(sender.draggingLocation, from: nil))
        if s != selected { selected = s; needsDisplay = true }
    }

    override func draggingEntered(_ sender: NSDraggingInfo) -> NSDragOperation { update(sender); return .copy }
    override func draggingUpdated(_ sender: NSDraggingInfo) -> NSDragOperation { update(sender); return .copy }

    override func draggingExited(_ sender: NSDraggingInfo?) {
        guard let w = window else { return }
        let m = NSEvent.mouseLocation
        if hypot(m.x - w.frame.minX - center.x, m.y - w.frame.minY - center.y) > outer { onLeave?() }
    }

    override func performDragOperation(_ sender: NSDraggingInfo) -> Bool {
        update(sender)
        let urls = sender.draggingPasteboard.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        onDrop?(urls, selected.map { titles[$0] })
        return selected != nil
    }
}
