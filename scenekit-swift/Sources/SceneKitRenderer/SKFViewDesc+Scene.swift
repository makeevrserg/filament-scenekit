import SceneKitFilament

extension SKFViewDesc {
    internal init(_ view: Sceneapi_V1_ViewDesc) {
        self.init()
        setBloom(view)
        setFog(view)
        setVignette(view)
        setSsao(view)
        setDepthOfField(view)
        setScreenSpaceReflections(view)
        setDynamicResolution(view)
        setVsmShadow(view)
        setSoftShadow(view)
        setMsaa(view)
        setTaa(view)
        antiAliasingNone = view.antiAliasing == .none
        ditheringNone = view.dithering == .none
        postProcessing = view.postProcessing
        shadowingEnabled = view.shadowingEnabled
        shadowType = Int32(view.shadowType.rawValue)
    }

    private static func float(_ has: Bool, _ value: Float) -> Float {
        has ? value : .nan
    }

    private static func int(_ has: Bool, _ value: Int32) -> Int32 {
        has ? value : Int32.min
    }

    private static func flag(_ has: Bool, _ value: Bool) -> Int8 {
        guard has else {
            return -1
        }
        return value ? 1 : 0
    }

    private mutating func setBloom(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasBloom else {
            return
        }
        let bloom: Sceneapi_V1_BloomDesc = view.bloom
        hasBloom = true
        bloomEnabled = bloom.enabled
        bloomStrength = Self.float(bloom.hasStrength, bloom.strength)
        bloomResolution = Self.int(bloom.hasResolution, bloom.resolution)
        bloomLevels = Self.int(bloom.hasLevels, bloom.levels)
        bloomThreshold = Self.flag(bloom.hasThreshold, bloom.threshold)
        bloomHighlight = Self.float(bloom.hasHighlight, bloom.highlight)
        bloomQuality = Int32(bloom.quality.rawValue)
        bloomLensFlare = bloom.lensFlare
    }

    private mutating func setFog(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasFog else {
            return
        }
        let fog: Sceneapi_V1_FogDesc = view.fog
        hasFog = true
        fogEnabled = fog.enabled
        fogDistance = Self.float(fog.hasDistance, fog.distance)
        fogMaximumOpacity = Self.float(fog.hasMaximumOpacity, fog.maximumOpacity)
        fogHeight = Self.float(fog.hasHeight, fog.height)
        fogHeightFalloff = Self.float(fog.hasHeightFalloff, fog.heightFalloff)
        fogDensity = Self.float(fog.hasDensity, fog.density)
        hasFogColor = fog.hasColor
        fogColor = (fog.color.r, fog.color.g, fog.color.b)
        fogColorFromIbl = fog.fogColorFromIbl
    }

    private mutating func setVignette(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasVignette else {
            return
        }
        let vignette: Sceneapi_V1_VignetteDesc = view.vignette
        hasVignette = true
        vignetteEnabled = vignette.enabled
        vignetteMidPoint = Self.float(vignette.hasMidPoint, vignette.midPoint)
        vignetteRoundness = Self.float(vignette.hasRoundness, vignette.roundness)
        vignetteFeather = Self.float(vignette.hasFeather, vignette.feather)
        hasVignetteColor = vignette.hasColor
        vignetteColor = (vignette.color.r, vignette.color.g, vignette.color.b)
    }

    private mutating func setSsao(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasSsao else {
            return
        }
        let ssao: Sceneapi_V1_SsaoDesc = view.ssao
        hasSsao = true
        ssaoEnabled = ssao.enabled
        ssaoRadius = Self.float(ssao.hasRadius, ssao.radius)
        ssaoPower = Self.float(ssao.hasPower, ssao.power)
        ssaoBias = Self.float(ssao.hasBias, ssao.bias)
        ssaoIntensity = Self.float(ssao.hasIntensity, ssao.intensity)
        ssaoResolution = Self.float(ssao.hasResolution, ssao.resolution)
        ssaoQuality = Int32(ssao.quality.rawValue)
    }

    private mutating func setDepthOfField(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasDepthOfField else {
            return
        }
        let dof: Sceneapi_V1_DepthOfFieldDesc = view.depthOfField
        hasDof = true
        dofEnabled = dof.enabled
        dofCocScale = Self.float(dof.hasCocScale, dof.cocScale)
        dofCocAspectRatio = Self.float(dof.hasCocAspectRatio, dof.cocAspectRatio)
        dofMaxApertureDiameter = Self.float(dof.hasMaxApertureDiameter, dof.maxApertureDiameter)
        dofNativeResolution = Self.flag(dof.hasNativeResolution, dof.nativeResolution)
        dofFilterNone = dof.filter == .none
        dofMaxForegroundCoc = dof.maxForegroundCoc
        dofMaxBackgroundCoc = dof.maxBackgroundCoc
        dofForegroundRingCount = dof.foregroundRingCount
        dofBackgroundRingCount = dof.backgroundRingCount
        dofFastGatherRingCount = dof.fastGatherRingCount
    }

    private mutating func setScreenSpaceReflections(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasScreenSpaceReflections else {
            return
        }
        let ssr: Sceneapi_V1_ScreenSpaceReflectionsDesc = view.screenSpaceReflections
        hasSsr = true
        ssrEnabled = ssr.enabled
        ssrThickness = Self.float(ssr.hasThickness, ssr.thickness)
        ssrBias = Self.float(ssr.hasBias, ssr.bias)
        ssrMaxDistance = Self.float(ssr.hasMaxDistance, ssr.maxDistance)
        ssrStride = Self.float(ssr.hasStride, ssr.stride)
    }

    private mutating func setDynamicResolution(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasDynamicResolution else {
            return
        }
        let resolution: Sceneapi_V1_DynamicResolutionDesc = view.dynamicResolution
        hasDynamicResolution = true
        dynamicResolutionEnabled = resolution.enabled
        dynamicResolutionMinScale = Self.float(resolution.hasMinScale, resolution.minScale)
        dynamicResolutionMaxScale = Self.float(resolution.hasMaxScale, resolution.maxScale)
        dynamicResolutionQuality = Int32(resolution.quality.rawValue)
    }

    private mutating func setVsmShadow(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasVsmShadow else {
            return
        }
        let vsm: Sceneapi_V1_VsmShadowDesc = view.vsmShadow
        hasVsm = true
        vsmAnisotropy = Self.int(vsm.hasAnisotropy, vsm.anisotropy)
        vsmMipmapping = Self.flag(vsm.hasMipmapping, vsm.mipmapping)
        vsmMsaaSamples = Self.int(vsm.hasMsaaSamples, vsm.msaaSamples)
        vsmHighPrecision = Self.flag(vsm.hasHighPrecision, vsm.highPrecision)
        vsmMinVarianceScale = Self.float(vsm.hasMinVarianceScale, vsm.minVarianceScale)
        vsmLightBleedReduction = Self.float(vsm.hasLightBleedReduction, vsm.lightBleedReduction)
    }

    private mutating func setSoftShadow(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasSoftShadow else {
            return
        }
        let soft: Sceneapi_V1_SoftShadowDesc = view.softShadow
        hasSoftShadow = true
        softShadowPenumbraScale = Self.float(soft.hasPenumbraScale, soft.penumbraScale)
        softShadowPenumbraRatioScale = Self.float(soft.hasPenumbraRatioScale, soft.penumbraRatioScale)
    }

    private mutating func setMsaa(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasMsaa else {
            return
        }
        let msaa: Sceneapi_V1_MsaaDesc = view.msaa
        hasMsaa = true
        msaaEnabled = msaa.enabled
        msaaSampleCount = Self.int(msaa.hasSampleCount, msaa.sampleCount)
    }

    private mutating func setTaa(_ view: Sceneapi_V1_ViewDesc) {
        guard view.hasTaa else {
            return
        }
        let taa: Sceneapi_V1_TaaDesc = view.taa
        hasTaa = true
        taaEnabled = taa.enabled
        taaFeedback = Self.float(taa.hasFeedback, taa.feedback)
        taaFilterWidth = Self.float(taa.hasFilterWidth, taa.filterWidth)
        taaSharpness = Self.float(taa.hasSharpness, taa.sharpness)
    }
}
