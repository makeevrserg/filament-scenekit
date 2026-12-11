import CoreGraphics
import Foundation
import ImageIO

internal enum RgbaImage {
    internal static let bytesPerPixel: Int = 4
    private static let colorChannels: Int = 3
    private static let halfAlphaDivisor: Int = 2

    internal static func white(width: Int, height: Int) -> Data {
        Data(repeating: .max, count: width * height * bytesPerPixel)
    }

    internal static func baked(_ data: Data, width: Int, height: Int) -> Data? {
        let lengthOffset: Int = Ktx2.levelIndexOffset + Ktx2.levelLengthOffset
        let size: Int = width * height * bytesPerPixel
        guard
            data.count > lengthOffset + MemoryLayout<Int64>.size,
            Ktx2.isKtx2(data),
            data.int32(at: Ktx2.supercompressionOffset) == 0,
            Int(data.int32(at: Ktx2.pixelWidthOffset)) == width,
            Int(data.int32(at: Ktx2.pixelHeightOffset)) == height,
            data.int64(at: lengthOffset) == size
        else {
            return nil
        }
        return data.region(Int(data.int64(at: Ktx2.levelIndexOffset)), size)
    }

    internal static func decode(_ bytes: Data, width: Int, height: Int) -> Data? {
        guard
            let source = CGImageSourceCreateWithData(bytes as CFData, nil),
            let image = CGImageSourceCreateImageAtIndex(source, 0, nil),
            image.width == width,
            image.height == height,
            let colorSpace = CGColorSpace(name: CGColorSpace.sRGB)
        else {
            return nil
        }
        let bytesPerRow: Int = width * bytesPerPixel
        var pixels: [UInt8] = .init(repeating: 0, count: bytesPerRow * height)
        let drawn: Bool = pixels.withUnsafeMutableBytes { raw in
            guard let context = CGContext(
                data: raw.baseAddress,
                width: width,
                height: height,
                bitsPerComponent: UInt8.bitWidth,
                bytesPerRow: bytesPerRow,
                space: colorSpace,
                bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue
            ) else {
                return false
            }
            context.draw(image, in: CGRect(x: 0, y: 0, width: width, height: height))
            return true
        }
        guard drawn else {
            return nil
        }
        unpremultiply(&pixels)
        return Data(pixels)
    }

    private static func unpremultiply(_ pixels: inout [UInt8]) {
        let maxChannel: Int = .init(UInt8.max)
        for pixel in stride(from: 0, to: pixels.count, by: bytesPerPixel) {
            let alpha: Int = .init(pixels[pixel + colorChannels])
            guard alpha > 0, alpha < maxChannel else {
                continue
            }
            for channel in 0..<colorChannels {
                let premultiplied: Int = .init(pixels[pixel + channel])
                let straight: Int = (premultiplied * maxChannel + alpha / halfAlphaDivisor) / alpha
                pixels[pixel + channel] = UInt8(min(maxChannel, straight))
            }
        }
    }
}
