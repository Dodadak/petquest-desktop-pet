import Foundation
import CryptoKit

enum DLCPack {
    static let magic = Data("PQDLC1".utf8)

    private static let a: [UInt8] = [0xf3, 0x4c, 0x18, 0x14, 0x3f, 0xd3, 0x6d, 0x22, 0x4b, 0xca, 0xb7, 0x40, 0x51, 0xbc, 0x38, 0xb7, 0xb4, 0xcd, 0xa1, 0xa3, 0x38, 0x0e, 0x9f, 0x65, 0x25, 0x37, 0xad, 0x37, 0xa3, 0xcc, 0x48, 0xcb]
    private static let b: [UInt8] = [0x92, 0xaa, 0x15, 0xb7, 0x39, 0x89, 0x93, 0xea, 0xbc, 0x72, 0xe8, 0x3b, 0xe6, 0x2d, 0xa2, 0x25, 0x48, 0xa1, 0x5f, 0x30, 0xcf, 0x28, 0xe4, 0x02, 0xef, 0x83, 0xf8, 0x47, 0x5e, 0xff, 0xf7, 0x90]
    static var key: SymmetricKey { SymmetricKey(data: zip(a, b).map { $0 ^ $1 }) }

    static func pack(_ files: [(path: String, data: Data)]) throws -> Data {
        var plain = Data()
        func put<T: FixedWidthInteger>(_ v: T) { withUnsafeBytes(of: v.littleEndian) { plain.append(contentsOf: $0) } }
        put(UInt32(files.count))
        for f in files {
            let name = Data(f.path.utf8)
            put(UInt16(name.count))
            plain.append(name)
            put(UInt32(f.data.count))
            plain.append(f.data)
        }
        let sealed = try AES.GCM.seal(plain, using: key)
        return magic + sealed.nonce.withUnsafeBytes { Data($0) } + sealed.ciphertext + sealed.tag
    }

    static func unpack(_ data: Data) -> [String: Data]? {
        let d = Data(data)
        guard d.count > magic.count + 12 + 16, d.prefix(magic.count) == magic,
              let nonce = try? AES.GCM.Nonce(data: d.subdata(in: magic.count..<magic.count + 12)),
              let box = try? AES.GCM.SealedBox(nonce: nonce, ciphertext: d.subdata(in: magic.count + 12..<d.count - 16), tag: d.suffix(16)),
              let plain = try? AES.GCM.open(box, using: key) else { return nil }
        let p = [UInt8](plain)
        var at = 0
        func take(_ n: Int) -> ArraySlice<UInt8>? {
            guard at + n <= p.count else { return nil }
            defer { at += n }
            return p[at..<at + n]
        }
        func int(_ n: Int) -> Int? { take(n).map { $0.reversed().reduce(0) { $0 << 8 | Int($1) } } }
        guard let count = int(4) else { return nil }
        var files: [String: Data] = [:]
        for _ in 0..<count {
            guard let nl = int(2), let name = take(nl).flatMap({ String(bytes: $0, encoding: .utf8) }),
                  let size = int(4), let body = take(size) else { return nil }
            files[name] = Data(body)
        }
        return files
    }
}
