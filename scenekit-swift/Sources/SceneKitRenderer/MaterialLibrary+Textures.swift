import Foundation
import SceneKitFilament

extension MaterialLibrary {
    internal func createInstanceTexture(rows: Int, columns: Int) -> OpaquePointer {
        guard let texture = skf_texture_create(
            engine,
            UInt32(columns),
            UInt32(rows),
            1,
            1,
            SKFTextureRGBA32F,
            false,
            false
        ) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        everyTexture.append(texture)
        return texture
    }

    internal func uploadInstances(_ texture: OpaquePointer, rows: UnsafeRawBufferPointer, columns: Int, height: Int) {
        let bytes: Int = columns * height * Self.texelBytes
        if rows.count == bytes {
            skf_texture_set_image(
                engine,
                texture,
                0,
                0,
                0,
                0,
                UInt32(columns),
                UInt32(height),
                1,
                rows.baseAddress,
                bytes,
                SKFTextureRGBA32F
            )
            return
        }
        var padded: [UInt8] = .init(repeating: 0, count: bytes)
        padded.withUnsafeMutableBytes { target in
            if let source = rows.baseAddress, let destination = target.baseAddress {
                destination.copyMemory(from: source, byteCount: min(rows.count, bytes))
            }
        }
        padded.withUnsafeBytes { buffer in
            skf_texture_set_image(
                engine,
                texture,
                0,
                0,
                0,
                0,
                UInt32(columns),
                UInt32(height),
                1,
                buffer.baseAddress,
                bytes,
                SKFTextureRGBA32F
            )
        }
    }

    internal func uploadInstancePositions(_ texture: OpaquePointer, rows: UnsafeRawBufferPointer, count: Int) -> Int {
        let stride: Int = Self.instanceColumns * Self.texelBytes
        guard count > 0, count <= rows.count / stride, let source = rows.baseAddress else {
            return 0
        }
        let bytes: Int = count * Self.texelBytes
        var positions: [UInt8] = .init(repeating: 0, count: bytes)
        positions.withUnsafeMutableBytes { target in
            guard let destination = target.baseAddress else {
                return
            }
            for row in 0..<count {
                let offset: Int = row * stride + Self.translationColumn * Self.texelBytes
                destination.advanced(by: row * Self.texelBytes).copyMemory(
                    from: source.advanced(by: offset),
                    byteCount: Self.texelBytes
                )
            }
        }
        positions.withUnsafeBytes { buffer in
            skf_texture_set_image(
                engine,
                texture,
                0,
                UInt32(Self.translationColumn),
                0,
                0,
                1,
                UInt32(count),
                1,
                buffer.baseAddress,
                bytes,
                SKFTextureRGBA32F
            )
        }
        return bytes
    }

    internal func releaseTexture(_ texture: OpaquePointer) {
        everyTexture.removeAll { $0 == texture }
        skf_texture_destroy(engine, texture)
    }

    internal func imageArray(_ sampler: SamplerSpec) -> OpaquePointer {
        if let texture = imageArrays[sampler.key] {
            return texture
        }
        let texture: OpaquePointer = buildImageArray(sampler)
        imageArrays[sampler.key] = texture
        return texture
    }

    private func buildImageArray(_ sampler: SamplerSpec) -> OpaquePointer {
        if sampler.textures.isEmpty {
            return fallbackArray
        }
        let layers: [AstcImage] = readAstcArray(sampler)
        if !layers.isEmpty {
            return uploadAstcArray(sampler, layers)
        }
        guard let texture = skf_texture_create(
            engine,
            UInt32(sampler.width),
            UInt32(sampler.height),
            UInt32(sampler.textures.count),
            .max,
            sampler.srgb ? SKFTextureSRGB8A8 : SKFTextureRGBA8,
            true,
            true
        ) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        for (layer, index) in sampler.textures.enumerated() {
            let pixels: Data = readBakedLayer(sampler, index) ?? decodeLayer(sampler, index)
            pixels.withUnsafeBytes { buffer in
                skf_texture_set_image(
                    engine,
                    texture,
                    0,
                    0,
                    0,
                    UInt32(layer),
                    UInt32(sampler.width),
                    UInt32(sampler.height),
                    1,
                    buffer.baseAddress,
                    buffer.count,
                    SKFTextureRGBA8
                )
            }
        }
        skf_texture_generate_mipmaps(engine, texture)
        everyTexture.append(texture)
        return texture
    }

    private func readAstcArray(_ sampler: SamplerSpec) -> [AstcImage] {
        guard runtime.isAstcSupported else {
            return []
        }
        var layers: [AstcImage] = []
        for index in sampler.textures {
            guard index < bakedAstcTextureUris.count, !bakedAstcTextureUris[index].isEmpty,
                let file = folder.data(bakedAstcTextureUris[index])
            else {
                return []
            }
            guard
                let image = AstcImage(ktx: file, width: sampler.width, height: sampler.height, isSrgb: sampler.srgb)
            else {
                let colorSpace: String = sampler.srgb ? "sRGB" : "linear"
                print(
                    "baked ASTC image \(bakedAstcTextureUris[index]) does not fit " +
                        "\(sampler.width)x\(sampler.height) \(colorSpace) 4x4 with a full mip chain"
                )
                return []
            }
            layers.append(image)
        }
        return layers
    }

    private func uploadAstcArray(_ sampler: SamplerSpec, _ layers: [AstcImage]) -> OpaquePointer {
        let format: SKFTextureFormat = sampler.srgb ? SKFTextureAstcSRGB : SKFTextureAstcRGBA
        guard let texture = skf_texture_create(
            engine,
            UInt32(sampler.width),
            UInt32(sampler.height),
            UInt32(layers.count),
            UInt8(layers[0].levels.count),
            format,
            true,
            false
        ) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        for (layer, image) in layers.enumerated() {
            for (level, data) in image.levels.enumerated() {
                data.withUnsafeBytes { buffer in
                    skf_texture_set_image(
                        engine,
                        texture,
                        UInt32(level),
                        0,
                        0,
                        UInt32(layer),
                        UInt32(Ktx2.levelSize(sampler.width, level)),
                        UInt32(Ktx2.levelSize(sampler.height, level)),
                        1,
                        buffer.baseAddress,
                        buffer.count,
                        format
                    )
                }
            }
        }
        everyTexture.append(texture)
        return texture
    }

    private func readBakedLayer(_ sampler: SamplerSpec, _ index: Int) -> Data? {
        guard index < bakedTextureUris.count, !bakedTextureUris[index].isEmpty else {
            return nil
        }
        let uri: String = bakedTextureUris[index]
        guard
            let file = folder.data(uri),
            let level = RgbaImage.baked(file, width: sampler.width, height: sampler.height)
        else {
            print("baked image \(uri) does not fit \(sampler.width)x\(sampler.height) RGBA8")
            return nil
        }
        return level
    }

    private func decodeLayer(_ sampler: SamplerSpec, _ index: Int) -> Data {
        let white: Data = RgbaImage.white(width: sampler.width, height: sampler.height)
        guard index < textureUris.count, !textureUris[index].isEmpty else {
            return white
        }
        let uri: String = textureUris[index]
        guard let bytes = folder.data(uri) else {
            print("image missing: \(uri)")
            return white
        }
        guard let pixels = RgbaImage.decode(bytes, width: sampler.width, height: sampler.height) else {
            print("image \(uri) does not decode to \(sampler.width)x\(sampler.height)")
            return white
        }
        return pixels
    }

    internal func solidArray() -> OpaquePointer {
        guard let texture = skf_texture_create(engine, 1, 1, 1, 1, SKFTextureRGBA8, true, false) else {
            preconditionFailure("Filament could not allocate a texture")
        }
        let white: Data = RgbaImage.white(width: 1, height: 1)
        white.withUnsafeBytes { buffer in
            skf_texture_set_image(
                engine, texture, 0, 0, 0, 0, 1, 1, 1, buffer.baseAddress, buffer.count, SKFTextureRGBA8
            )
        }
        everyTexture.append(texture)
        return texture
    }
}
