import Foundation
import SceneKitFilament

extension CompileVariants {
    internal init(
        flags: SKFViewFlags,
        description: Sceneapi_V1_SceneDescription,
        firstVisible: Data,
        sceneLights: [Sceneapi_V1_LightDesc],
        castsShadows: Bool
    ) {
        let firstLights: [Sceneapi_V1_LightDesc] = description.nodes.enumerated().compactMap { index, node in
            guard index < firstVisible.count, firstVisible[firstVisible.startIndex + index] != 0, node.hasLight
            else {
                return nil
            }
            return description.lights[safe: Int(node.light)]
        }
        let lighting: UInt32 = Self.lightingVariants(sceneLights)
        let receivesShadows: Bool = flags.shadowing && castsShadows
        var scene: UInt32 = lighting
        if receivesShadows { scene |= UInt32(SKFVariantShadowReceiver) }
        if receivesShadows, flags.vsm { scene |= UInt32(SKFVariantVsm) }
        if flags.fog { scene |= UInt32(SKFVariantFog) }
        if flags.ssr { scene |= UInt32(SKFVariantSsr) }
        let hasDepthPass: Bool = receivesShadows || flags.ambientOcclusion || flags.temporalAntiAliasing
        let firstLighting: UInt32 = Self.lightingVariants(firstLights)
        let laterLighting: UInt32 = lighting & ~firstLighting
        let fog: UInt32 = flags.fog ? UInt32(SKFVariantFog) : 0
        let depthVariants: UInt32 = UInt32(SKFVariantVsm) | UInt32(SKFVariantSsr)
        self.init(
            scene: scene,
            firstFrame: scene & ~laterLighting,
            firstFrameConstants: firstLighting | fog,
            firstFrameDepth: hasDepthPass || flags.ssr ? scene & depthVariants : nil
        )
    }

    private static func lightingVariants(_ lights: [Sceneapi_V1_LightDesc]) -> UInt32 {
        let directional: Int = lights.filter { $0.lightType == .directional }.count
        var variants: UInt32 = 0
        if directional > 0 { variants |= UInt32(SKFVariantDirectionalLighting) }
        if lights.count > directional { variants |= UInt32(SKFVariantDynamicLighting) }
        return variants
    }
}
