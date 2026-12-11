import Foundation
import SceneKitFilament

private func f(_ has: Bool, _ value: Float) -> Float { has ? value : .nan }
private func i(_ has: Bool, _ value: Int32) -> Int32 { has ? value : Int32.min }
private func b(_ has: Bool, _ value: Bool) -> Int8 { has ? (value ? 1 : 0) : -1 }

final class SceneLook {
    private let stage: OpaquePointer
    private let toneMapping: Sceneapi_V1_ToneMappingDesc?
    private var saturation: Float = 1

    init(stage: OpaquePointer, view: Sceneapi_V1_ViewDesc?, environment: Sceneapi_V1_EnvironmentDesc?, castsShadows: Bool, folder: SceneFolder) {
        self.stage = stage
        toneMapping = view.flatMap { $0.hasToneMapping ? $0.toneMapping : nil }
        if let view { applyView(view) }
        if !castsShadows { skf_stage_set_shadowing(stage, false) }
        applyToneMapping()
        if let environment { applyEnvironment(environment, folder: folder) }
    }

    func setSaturation(_ value: Float) {
        guard value != saturation else { return }
        saturation = value
        applyToneMapping()
    }

    private func applyView(_ v: Sceneapi_V1_ViewDesc) {
        var d = SKFViewDesc()
        if v.hasBloom {
            let o = v.bloom
            d.hasBloom = true
            d.bloomEnabled = o.enabled
            d.bloomStrength = f(o.hasStrength, o.strength)
            d.bloomResolution = i(o.hasResolution, o.resolution)
            d.bloomLevels = i(o.hasLevels, o.levels)
            d.bloomThreshold = b(o.hasThreshold, o.threshold)
            d.bloomHighlight = f(o.hasHighlight, o.highlight)
            d.bloomQuality = Int32(o.quality.rawValue)
            d.bloomLensFlare = o.lensFlare
        }
        if v.hasFog {
            let o = v.fog
            d.hasFog = true
            d.fogEnabled = o.enabled
            d.fogDistance = f(o.hasDistance, o.distance)
            d.fogMaximumOpacity = f(o.hasMaximumOpacity, o.maximumOpacity)
            d.fogHeight = f(o.hasHeight, o.height)
            d.fogHeightFalloff = f(o.hasHeightFalloff, o.heightFalloff)
            d.fogDensity = f(o.hasDensity, o.density)
            d.hasFogColor = o.hasColor
            d.fogColor = (o.color.r, o.color.g, o.color.b)
            d.fogColorFromIbl = o.fogColorFromIbl
        }
        if v.hasVignette {
            let o = v.vignette
            d.hasVignette = true
            d.vignetteEnabled = o.enabled
            d.vignetteMidPoint = f(o.hasMidPoint, o.midPoint)
            d.vignetteRoundness = f(o.hasRoundness, o.roundness)
            d.vignetteFeather = f(o.hasFeather, o.feather)
            d.hasVignetteColor = o.hasColor
            d.vignetteColor = (o.color.r, o.color.g, o.color.b)
        }
        if v.hasSsao {
            let o = v.ssao
            d.hasSsao = true
            d.ssaoEnabled = o.enabled
            d.ssaoRadius = f(o.hasRadius, o.radius)
            d.ssaoPower = f(o.hasPower, o.power)
            d.ssaoBias = f(o.hasBias, o.bias)
            d.ssaoIntensity = f(o.hasIntensity, o.intensity)
            d.ssaoResolution = f(o.hasResolution, o.resolution)
            d.ssaoQuality = Int32(o.quality.rawValue)
        }
        if v.hasDepthOfField {
            let o = v.depthOfField
            d.hasDof = true
            d.dofEnabled = o.enabled
            d.dofCocScale = f(o.hasCocScale, o.cocScale)
            d.dofCocAspectRatio = f(o.hasCocAspectRatio, o.cocAspectRatio)
            d.dofMaxApertureDiameter = f(o.hasMaxApertureDiameter, o.maxApertureDiameter)
            d.dofNativeResolution = b(o.hasNativeResolution, o.nativeResolution)
            d.dofFilterNone = o.filter == .none
            d.dofMaxForegroundCoc = o.maxForegroundCoc
            d.dofMaxBackgroundCoc = o.maxBackgroundCoc
            d.dofForegroundRingCount = o.foregroundRingCount
            d.dofBackgroundRingCount = o.backgroundRingCount
            d.dofFastGatherRingCount = o.fastGatherRingCount
        }
        if v.hasScreenSpaceReflections {
            let o = v.screenSpaceReflections
            d.hasSsr = true
            d.ssrEnabled = o.enabled
            d.ssrThickness = f(o.hasThickness, o.thickness)
            d.ssrBias = f(o.hasBias, o.bias)
            d.ssrMaxDistance = f(o.hasMaxDistance, o.maxDistance)
            d.ssrStride = f(o.hasStride, o.stride)
        }
        if v.hasDynamicResolution {
            let o = v.dynamicResolution
            d.hasDynamicResolution = true
            d.dynamicResolutionEnabled = o.enabled
            d.dynamicResolutionMinScale = f(o.hasMinScale, o.minScale)
            d.dynamicResolutionMaxScale = f(o.hasMaxScale, o.maxScale)
            d.dynamicResolutionQuality = Int32(o.quality.rawValue)
        }
        if v.hasVsmShadow {
            let o = v.vsmShadow
            d.hasVsm = true
            d.vsmAnisotropy = i(o.hasAnisotropy, o.anisotropy)
            d.vsmMipmapping = b(o.hasMipmapping, o.mipmapping)
            d.vsmMsaaSamples = i(o.hasMsaaSamples, o.msaaSamples)
            d.vsmHighPrecision = b(o.hasHighPrecision, o.highPrecision)
            d.vsmMinVarianceScale = f(o.hasMinVarianceScale, o.minVarianceScale)
            d.vsmLightBleedReduction = f(o.hasLightBleedReduction, o.lightBleedReduction)
        }
        if v.hasSoftShadow {
            let o = v.softShadow
            d.hasSoftShadow = true
            d.softShadowPenumbraScale = f(o.hasPenumbraScale, o.penumbraScale)
            d.softShadowPenumbraRatioScale = f(o.hasPenumbraRatioScale, o.penumbraRatioScale)
        }
        if v.hasMsaa {
            d.hasMsaa = true
            d.msaaEnabled = v.msaa.enabled
            d.msaaSampleCount = i(v.msaa.hasSampleCount, v.msaa.sampleCount)
        }
        if v.hasTaa {
            let o = v.taa
            d.hasTaa = true
            d.taaEnabled = o.enabled
            d.taaFeedback = f(o.hasFeedback, o.feedback)
            d.taaFilterWidth = f(o.hasFilterWidth, o.filterWidth)
            d.taaSharpness = f(o.hasSharpness, o.sharpness)
        }
        d.antiAliasingNone = v.antiAliasing == .none
        d.ditheringNone = v.dithering == .none
        d.postProcessing = v.postProcessing
        d.shadowingEnabled = v.shadowingEnabled
        d.shadowType = Int32(v.shadowType.rawValue)
        skf_stage_apply_view(stage, &d)
    }

    private func applyToneMapping() {
        let tone = toneMapping
        skf_stage_set_color_grading(stage, Int32(tone?.toneMapper.rawValue ?? 0), tone?.exposure ?? 0, saturation,
                                    tone?.luminanceScaling ?? false, tone?.gamutMapping ?? false)
    }

    private func applyEnvironment(_ environment: Sceneapi_V1_EnvironmentDesc, folder: SceneFolder) {
        if environment.hasClearColor_p {
            let c = environment.clearColor_p
            skf_stage_set_clear_color(stage, c.r, c.g, c.b, 1)
        }
        for ibl in environment.ibl {
            if ibl.lights { loadIndirectLight(ibl, folder: folder) }
            if ibl.visible { loadSkybox(ibl.uid, folder: folder) }
        }
    }

    private func loadIndirectLight(_ ibl: Sceneapi_V1_IblDesc, folder: SceneFolder) {
        let file = "assets/ibl/\(ibl.uid)_ibl.ktx"
        guard let bytes = folder.data(file) else { return print("environment file missing: \(file)") }
        let loaded = bytes.withUnsafeBytes { skf_stage_set_indirect_light(stage, $0.baseAddress, $0.count, ibl.intensity) }
        if !loaded { print("environment \(file) has no spherical harmonics") }
    }

    private func loadSkybox(_ uid: String, folder: SceneFolder) {
        let file = "assets/ibl/\(uid)_skybox.ktx"
        guard let bytes = folder.data(file) else { return print("environment file missing: \(file)") }
        _ = bytes.withUnsafeBytes { skf_stage_set_skybox(stage, $0.baseAddress, $0.count) }
    }
}
