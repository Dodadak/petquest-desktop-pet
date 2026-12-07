import AppKit


struct ImportError: LocalizedError {
    let errorDescription: String?
    init(_ message: String) { errorDescription = message }
}

enum CharacterImporter {
    static let requiredTags = ["Walk_Left", "Walk_Right", "Front_Idle", "Fall_Down"]
    static let pad = 4
    static let margin = 6

    static let folder: URL = {
        if let path = Bundle.main.object(forInfoDictionaryKey: "PetQuestCharactersFolder") as? String {
            return URL(fileURLWithPath: path, isDirectory: true)
        }
        return FileManager.default.urls(for: .applicationSupportDirectory, in: .userDomainMask)[0]
            .appendingPathComponent("PetQuest/Characters", isDirectory: true)
    }()

    static let dlc: URL? = (Bundle.main.object(forInfoDictionaryKey: "PetQuestDLCFolder") as? String)
        .map { URL(fileURLWithPath: $0, isDirectory: true) }
        .flatMap { FileManager.default.fileExists(atPath: $0.path) ? $0 : nil }

    enum DLCFiles {
        static let pak: [String: Data] = {
            let url = Bundle.main.url(forResource: "dlc", withExtension: "pak") ?? dlc?.appendingPathComponent("dlc.pak")
            return url.flatMap { try? Data(contentsOf: $0) }.flatMap(DLCPack.unpack) ?? [:]
        }()

        static func data(_ path: String) -> Data? {
            dlc.flatMap { try? Data(contentsOf: $0.appendingPathComponent(path)) } ?? pak[path]
        }
    }

    static let titles: [String: String] = DLCFiles.data("characters/names.json")
        .flatMap { try? JSONSerialization.jsonObject(with: $0) as? [String: String] } ?? [:]
    static func title(of name: String) -> String { titles[name] ?? name }

    static var folders: [URL] { [folder] + (dlc.map { [$0.appendingPathComponent("characters", isDirectory: true)] } ?? []) }

    static func location(of name: String) -> URL {
        folders.first { FileManager.default.fileExists(atPath: $0.appendingPathComponent("\(name).json").path) } ?? folder
    }

    static func savedNames() -> [String] {
        var names: [String] = []
        for dir in folders {
            let files = (try? FileManager.default.contentsOfDirectory(atPath: dir.path)) ?? []
            names += files.filter { $0.hasSuffix(".json") }.map { String($0.dropLast(5)) }
                .filter { FileManager.default.fileExists(atPath: dir.appendingPathComponent("\($0).png").path) && !names.contains($0) }
        }
        names += DLCFiles.pak.keys.filter { $0.hasPrefix("characters/") && $0.hasSuffix(".json") }
            .map { String($0.dropFirst("characters/".count).dropLast(5)) }
            .filter { DLCFiles.pak["characters/\($0).png"] != nil && !names.contains($0) }
        return names.sorted { $0.localizedStandardCompare($1) == .orderedAscending }
    }

    static func remove(_ name: String, withSource: Bool = false) {
        let dir = location(of: name)
        for ext in ["png", "json"] + (withSource ? sourceExtensions : []) {
            try? FileManager.default.removeItem(at: dir.appendingPathComponent("\(name).\(ext)"))
        }
    }

    static func removeOldDLCCopies() {
        let inFolder = dlc.map { (try? FileManager.default.contentsOfDirectory(atPath: $0.appendingPathComponent("characters").path)) ?? [] } ?? []
        let inPak = DLCFiles.pak.keys.filter { $0.hasPrefix("characters/") }.map { String($0.dropFirst("characters/".count)) }
        let names = Set((inFolder + inPak).filter { $0.hasSuffix(".json") }.map { String($0.dropLast(5)) })
        for name in names {
            let files = (["png", "json"] + sourceExtensions).map { folder.appendingPathComponent("\(name).\($0)") }
            guard files.contains(where: { FileManager.default.fileExists(atPath: $0.path) }) else { continue }
            files.forEach { try? FileManager.default.removeItem(at: $0) }
            Log.write("내 캐릭터 폴더의 예전 DLC 캐릭터 '\(name)' 지움")
        }
    }

    static let sourceExtensions = ["aseprite", "ase"]
    static let version = 9

    static func convertedVersion(_ json: URL) -> Int {
        ((try? JSONSerialization.jsonObject(with: Data(contentsOf: json))) as? [String: Any])?["importVersion"] as? Int ?? 1
    }

    static func pendingSources() -> [(name: String, url: URL, modified: Date)] {
        let files = folders.flatMap { (try? FileManager.default.contentsOfDirectory(at: $0, includingPropertiesForKeys: [.contentModificationDateKey])) ?? [] }
        func modified(_ url: URL) -> Date? { try? url.resourceValues(forKeys: [.contentModificationDateKey]).contentModificationDate }
        return files.compactMap { url in
            let folder = url.deletingLastPathComponent()
            guard sourceExtensions.contains(url.pathExtension.lowercased()), let m = modified(url) else { return nil }
            let name = url.deletingPathExtension().lastPathComponent
            let json = folder.appendingPathComponent("\(name).json")
            if let done = modified(json), done >= m, convertedVersion(json) >= version,
               FileManager.default.fileExists(atPath: folder.appendingPathComponent("\(name).png").path) { return nil }
            return (name, url, m)
        }
    }

    static func findAseprite() -> String? {
        let home = FileManager.default.homeDirectoryForCurrentUser.path
        return [
            "/Applications/Aseprite.app/Contents/MacOS/aseprite",
            "\(home)/Applications/Aseprite.app/Contents/MacOS/aseprite",
            "\(home)/Library/Application Support/Steam/steamapps/common/Aseprite/Aseprite.app/Contents/MacOS/aseprite",
        ].first { FileManager.default.isExecutableFile(atPath: $0) }
    }

    static func importFile(_ url: URL, as name: String, into: URL = folder) throws {
        let tmp = FileManager.default.temporaryDirectory.appendingPathComponent("petquest-\(UUID().uuidString)")
        try FileManager.default.createDirectory(at: tmp, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: tmp) }

        let sheetURL: URL, jsonURL: URL
        if url.pathExtension.lowercased() == "json" {
            jsonURL = url
            let meta = (try? JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])?["meta"] as? [String: Any]
            let image = meta?["image"] as? String ?? url.deletingPathExtension().lastPathComponent + ".png"
            sheetURL = url.deletingLastPathComponent().appendingPathComponent(image)
        } else {
            guard let aseprite = findAseprite() else {
                throw ImportError(L("Aseprite 앱을 찾지 못했어요.\nAseprite에서 [파일 → 스프라이트 시트 내보내기]로 PNG와 JSON(배열, 태그 포함)을 만든 뒤 그 .json 파일을 골라 주세요."))
            }
            sheetURL = tmp.appendingPathComponent("sheet.png")
            jsonURL = tmp.appendingPathComponent("sheet.json")
            let p = Process()
            p.executableURL = URL(fileURLWithPath: aseprite)
            p.arguments = ["-b", url.path, "--list-tags", "--sheet", sheetURL.path, "--data", jsonURL.path,
                           "--format", "json-array", "--sheet-type", "rows"]
            p.standardOutput = FileHandle.nullDevice
            p.standardError = FileHandle.nullDevice
            try p.run()
            p.waitUntilExit()
            guard p.terminationStatus == 0 else { throw ImportError(L("Aseprite가 파일을 내보내지 못했어요.")) }
        }
        try convert(sheet: sheetURL, json: jsonURL, name: name, into: into)
    }


    struct Canvas {
        let w: Int, h: Int
        var px: [UInt8]
        init(w: Int, h: Int) { self.w = w; self.h = h; px = [UInt8](repeating: 0, count: w * h * 4) }
        func alpha(_ x: Int, _ y: Int) -> UInt8 { px[(y * w + x) * 4 + 3] }
    }

    static func convert(sheet sheetURL: URL, json jsonURL: URL, name: String, into folder: URL) throws {
        guard let root = (try? JSONSerialization.jsonObject(with: Data(contentsOf: jsonURL))) as? [String: Any] else {
            throw ImportError(L("JSON 파일을 읽지 못했어요."))
        }
        var frameList: [[String: Any]] = []
        if let arr = root["frames"] as? [[String: Any]] {
            frameList = arr
        } else if let dict = root["frames"] as? [String: [String: Any]] {
            func number(_ key: String) -> Int {
                Int(key.split(whereSeparator: { !$0.isNumber }).last ?? "") ?? 0
            }
            frameList = dict.keys.sorted { number($0) < number($1) }.map { dict[$0]! }
        }
        guard !frameList.isEmpty else { throw ImportError(L("JSON에 프레임이 없어요.")) }

        let meta = root["meta"] as? [String: Any]
        var srcTags: [String: [Int]] = [:]
        for t in meta?["frameTags"] as? [[String: Any]] ?? [] {
            if let n = t["name"] as? String, let a = t["from"] as? Int, let b = t["to"] as? Int, a <= b {
                srcTags[n] = Array(a...b)
            }
        }
        let missing = requiredTags.filter { srcTags[$0] == nil }
        guard missing.isEmpty else {
            throw ImportError(L("필요한 태그가 없어요: {}\n\nAseprite 태그 이름을 Walk_Left, Walk_Right, Front_Idle, Fall_Down으로 맞춰 주세요.", missing.joined(separator: ", ")))
        }

        guard let src = CGImageSourceCreateWithURL(sheetURL as CFURL, nil),
              let sheet = CGImageSourceCreateImageAtIndex(src, 0, nil) else { throw ImportError(L("시트 그림(PNG)을 읽지 못했어요.")) }
        var sheetPx = Canvas(w: sheet.width, h: sheet.height)
        sheetPx.px.withUnsafeMutableBytes { raw in
            let ctx = CGContext(data: raw.baseAddress, width: sheet.width, height: sheet.height, bitsPerComponent: 8,
                                bytesPerRow: sheet.width * 4, space: CGColorSpaceCreateDeviceRGB(),
                                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)
            ctx?.draw(sheet, in: CGRect(x: 0, y: 0, width: sheet.width, height: sheet.height))
        }
        func int(_ d: Any?, _ k: String) -> Int { (d as? [String: Any])?[k] as? Int ?? 0 }
        var frames: [Canvas] = [], durations: [Int] = []
        for f in frameList {
            guard f["rotated"] as? Bool != true else { throw ImportError(L("회전된 시트는 못 읽어요. 내보낼 때 회전을 꺼 주세요.")) }
            let r = f["frame"], s = f["spriteSourceSize"], size = f["sourceSize"]
            let fw = int(r, "w"), fh = int(r, "h")
            var c = Canvas(w: max(int(size, "w"), fw), h: max(int(size, "h"), fh))
            let ox = int(s, "x"), oy = int(s, "y"), sx = int(r, "x"), sy = int(r, "y")
            for y in 0..<fh where sy + y < sheetPx.h && oy + y < c.h {
                for x in 0..<fw where sx + x < sheetPx.w && ox + x < c.w {
                    let a = ((sy + y) * sheetPx.w + sx + x) * 4, b = ((oy + y) * c.w + ox + x) * 4
                    c.px[b..<(b + 4)] = sheetPx.px[a..<(a + 4)]
                }
            }
            frames.append(c)
            durations.append(f["duration"] as? Int ?? 100)
        }
        let W = frames[0].w, H = frames[0].h
        guard frames.allSatisfy({ $0.w == W && $0.h == H }) else { throw ImportError(L("프레임 크기가 서로 달라요.")) }

        for i in srcTags["Jump"] ?? [] where i < frames.count {
            let strong = (0..<(W * H)).map { frames[i].px[$0 * 4 + 3] >= 160 }
            for y in 0..<H { for x in 0..<W {
                let a = frames[i].alpha(x, y)
                guard a > 0 && a < 96 else { continue }
                var near = false
                for dy in -2...2 where !near { for dx in -2...2 where abs(dx) + abs(dy) <= 2 {
                    let nx = x + dx, ny = y + dy
                    if nx >= 0 && nx < W && ny >= 0 && ny < H && strong[ny * W + nx] { near = true; break }
                } }
                if !near { let o = (y * W + x) * 4; frames[i].px[o..<(o + 4)] = [0, 0, 0, 0] }
            } }
        }

        var minX = W, maxX = -1, minY = H, maxY = -1
        for c in frames {
            for y in 0..<H { for x in 0..<W where c.alpha(x, y) > 0 {
                minX = min(minX, x); maxX = max(maxX, x); minY = min(minY, y); maxY = max(maxY, y)
            } }
        }
        guard maxX >= 0 else { throw ImportError(L("그림이 비어 있어요.")) }
        var walkBottom = 0
        for i in srcTags["Walk_Left"]! + srcTags["Walk_Right"]! where i < frames.count {
            for y in stride(from: H - 1, through: 0, by: -1) where (0..<W).contains(where: { frames[i].alpha($0, y) > 0 }) {
                walkBottom = max(walkBottom, y); break
            }
        }
        let cx = Double(minX + maxX + 1) / 2
        let half = max(cx - Double(minX - margin), Double(maxX + 1 + margin) - cx)
        let x0 = Int((cx - half).rounded()), x1 = Int((cx + half).rounded())
        let y0 = minY - margin, y1 = max(maxY + 1, walkBottom + 1 + pad)
        let footPad = y1 - walkBottom - 1
        let cw = x1 - x0, ch = y1 - y0

        let fall = srcTags["Fall_Down"]!
        func at(_ list: [Int], _ k: Int, of total: Int = 24) -> Int {
            list[min(list.count - 1, k * list.count / total)]
        }
        var dizzyHold: Double?
        var plan: [(String, [Int], Int?)] = [
            ("IdleFront", srcTags["Front_Idle"]!, nil),
            ("MoveLeft", srcTags["Walk_Left"]!, nil),
            ("MoveRight", srcTags["Walk_Right"]!, nil),
        ]
        if fall.count >= 48 {
            let k = { (n: Int) in at(fall, n, of: 48) }
            var still = fall.count
            while still > k(10) - fall[0] + 1 && frames[fall[still - 2]].px == frames[fall.last!].px { still -= 1 }
            plan += [
                ("Flail", [k(0), k(3)], 90),
                ("Brace", [k(8)], 100),
                ("Crash", Array(fall[k(10) - fall[0]..<still]).enumerated()
                    .filter { $0.offset == 0 || frames[$0.element].px != frames[fall[k(10) - fall[0] + $0.offset - 1]].px }
                    .map(\.element), 45),
                ("Dizzy", [fall.last!], 1000),
                ("Recover", Array(fall[k(10) - fall[0]..<still].reversed()), 30),
            ]
        } else if let hold = fall.indices.max(by: { durations[fall[$0]] < durations[fall[$1]] }), durations[fall[hold]] >= 500 {
            let bottoms = fall.map { f in (0..<frames[f].h).last { y in (0..<frames[f].w).contains { frames[f].alpha($0, y) > 50 } } ?? 0 }
            let ground = bottoms.max() ?? 0
            let land = (0..<hold).first { bottoms[$0] >= ground - 2 } ?? max(0, hold - 1)
            let air = Array(fall[..<max(land, 1)])
            plan += [
                ("Flail", [air[0], air[air.count / 3], air[2 * air.count / 3], air[air.count / 3]], 90),
                ("Brace", [fall[max(0, land - 1)]], 100),
                ("Crash", land < hold ? Array(fall[land..<hold]) : [fall[hold]], 45),
                ("Dizzy", [fall[hold]], durations[fall[hold]]),
                ("Recover", hold + 1 < fall.count ? Array(fall[(hold + 1)...]) : [fall[hold]], nil),
            ]
            dizzyHold = Double(durations[fall[hold]]) / 1000
        } else {
            let landedFrom = min(fall.count - 1, 8 * fall.count / 24)
            plan += [
                ("Flail", [at(fall, 0), at(fall, 1), at(fall, 2), at(fall, 1)], 90),
                ("Brace", [at(fall, 4)], 100),
                ("Crash", Array(fall[min(fall.count - 1, 6 * fall.count / 24)...]), 24),
                ("Dizzy", [fall.last!], 1000),
                ("Recover", Array(fall[landedFrom...].reversed()), 30),
            ]
        }
        if let pat = srcTags["Head_Pat"] { plan.append(("Pat", pat, 25)) }
        let sides = ["Left", "Right"]
        for side in sides { if let b = srcTags["Wall_Bump_\(side)"] { plan.append(("WallBump\(side)", b, nil)) } }
        for side in sides { if let t = srcTags["Thrown_Wall_\(side)"] { plan.append(("WallHit\(side)", Array(t.prefix(max(1, t.count * 3 / 4))), 22)) } }
        for side in sides { if let t = srcTags["Thrown_Wall_\(side)"] { plan.append(("WallDrop\(side)", [t.last!], 1000)) } }
        if let l = srcTags["Scruff_Lift"] { plan.append(("ScruffLift", l, nil)) }
        if let h = srcTags["Scruff_Hold"] { plan.append(("ScruffHold", h, nil)) }
        for (tag, src) in [("SitDown", "Sit_Down"), ("SitIdle", "Sit_Idle"), ("SitUp", "Sit_Up"),
                           ("HangGrab", "Window_Grab"), ("HangUnder", "Window_Hang")] + specialActions.flatMap(\.importTags) {
            if let f = srcTags[src] { plan.append((tag, f, nil)) }
        }
        if let j = srcTags["Jump"], j.count >= 4 {
            let a = 7 * j.count / 24, b = 12 * j.count / 24, c = 18 * j.count / 24
            plan.append(("JumpPrep", Array(j[..<max(a, 1)]), nil))
            plan.append(("JumpUp", Array(j[max(a, 1)..<max(b, 2)]), nil))
            plan.append(("JumpAir", Array(j[max(b, 2)..<max(c, 3)]), nil))
            plan.append(("JumpLand", Array(j[max(c, 3)...]), nil))
        }

        var order: [Int] = [], tags: [String: [String: Int]] = [:]
        for (tag, ids, ms) in plan {
            let ids = ids.filter { $0 < frames.count }
            guard !ids.isEmpty else { continue }
            let avg = Int((Double(ids.map { durations[$0] }.reduce(0, +)) / Double(ids.count)).rounded())
            tags[tag] = ["from": order.count, "to": order.count + ids.count - 1, "duration": ms ?? max(avg, 1)]
            order += ids
        }

        var strip = Canvas(w: cw * order.count, h: ch)
        for (n, i) in order.enumerated() {
            for y in 0..<ch where y0 + y >= 0 && y0 + y < H {
                for x in 0..<cw where x0 + x >= 0 && x0 + x < W {
                    let a = ((y0 + y) * W + x0 + x) * 4, b = (y * strip.w + n * cw + x) * 4
                    strip.px[b..<(b + 4)] = frames[i].px[a..<(a + 4)]
                }
            }
        }
        func cellAlpha(_ n: Int, _ x: Int, _ y: Int) -> UInt8 { strip.alpha(n * cw + x, y) }

        var gaps: [Double] = []
        for tag in ["MoveLeft", "MoveRight"] {
            guard let t = tags[tag] else { continue }
            for n in t["from"]!...t["to"]! {
                let top = max(0, ch - footPad - 6), bottom = ch - footPad
                var seen = Set<Int>(), centers: [Double] = []
                for y in top..<bottom { for x in 0..<cw where cellAlpha(n, x, y) > 100 && !seen.contains(y * cw + x) {
                    var stack = [(x, y)], xs: [Int] = []
                    seen.insert(y * cw + x)
                    while let (px, py) = stack.popLast() {
                        xs.append(px)
                        for (nx, ny) in [(px - 1, py), (px + 1, py), (px, py - 1), (px, py + 1)]
                        where nx >= 0 && nx < cw && ny >= top && ny < bottom && cellAlpha(n, nx, ny) > 100 && !seen.contains(ny * cw + nx) {
                            seen.insert(ny * cw + nx); stack.append((nx, ny))
                        }
                    }
                    if xs.count > 15 { centers.append(Double(xs.reduce(0, +)) / Double(xs.count)) }
                } }
                if centers.count >= 2 { gaps.append(centers.max()! - centers.min()!) }
            }
        }
        var walkSpeed = 80.0
        if !gaps.isEmpty, let t = tags["MoveRight"] {
            let g = gaps.sorted(), median = (g[(g.count - 1) / 2] + g[g.count / 2]) / 2
            walkSpeed = median / (Double(t["to"]! - t["from"]! + 1) / 2 * Double(t["duration"]!) / 1000)
        }

        let idle = tags["IdleFront"]!["from"]!
        let rows = (0..<ch).filter { y in (0..<cw).contains { cellAlpha(idle, $0, y) > 100 } }
        let standHeight = max(1, (rows.last ?? ch - 1) - (rows.first ?? 0) + 1)

        try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        let pngURL = folder.appendingPathComponent("\(name).png")
        let sw = strip.w, sh = strip.h
        let image: CGImage? = strip.px.withUnsafeMutableBytes { raw in
            CGContext(data: raw.baseAddress, width: sw, height: sh, bitsPerComponent: 8, bytesPerRow: sw * 4,
                      space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)?.makeImage()
        }
        guard let image, let dest = CGImageDestinationCreateWithURL(pngURL as CFURL, "public.png" as CFString, 1, nil) else {
            throw ImportError(L("그림을 저장하지 못했어요."))
        }
        CGImageDestinationAddImage(dest, image, nil)
        guard CGImageDestinationFinalize(dest) else { throw ImportError(L("그림을 저장하지 못했어요.")) }
        var info: [String: Any] = ["cellWidth": cw, "cellHeight": ch, "frameCount": order.count, "standHeight": standHeight,
                                   "footPad": footPad, "walkSpeed": walkSpeed, "tags": tags,
                                   "importVersion": version]
        if let dizzyHold { info["dizzyHold"] = dizzyHold }
        try JSONSerialization.data(withJSONObject: info, options: [.prettyPrinted])
            .write(to: folder.appendingPathComponent("\(name).json"))
    }
}
