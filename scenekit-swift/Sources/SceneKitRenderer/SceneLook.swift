import Foundation
import SceneKitFilament

internal final class SceneLook {
    private let stage: OpaquePointer
    private let toneMapping: Sceneapi_V1_ToneMappingDesc?
    private var saturation: Float = 1

    internal init(
        stage: OpaquePointer,
        view: Sceneapi_V1_ViewDesc?,
        environment: Sceneapi_V1_EnvironmentDesc?,
        castsShadows: Bool,
        folder: SceneFolder
    ) {
        self.stage = stage
        toneMapping = view.flatMap { $0.hasToneMapping ? $0.toneMapping : nil }
        if let view {
            var desc: SKFViewDesc = .init(view)
            skf_stage_apply_view(stage, &desc)
        }
        if !castsShadows {
            skf_stage_set_shadowing(stage, false)
        }
        applyToneMapping()
        if let environment {
            applyEnvironment(environment, folder: folder)
        }
    }

    internal func setSaturation(_ value: Float) {
        guard value != saturation else {
            return
        }
        saturation = value
        applyToneMapping()
    }

    private func applyToneMapping() {
        skf_stage_set_color_grading(
            stage,
            Int32(toneMapping?.toneMapper.rawValue ?? 0),
            toneMapping?.exposure ?? 0,
            saturation,
            toneMapping?.luminanceScaling ?? false,
            toneMapping?.gamutMapping ?? false
        )
    }

    private func applyEnvironment(_ environment: Sceneapi_V1_EnvironmentDesc, folder: SceneFolder) {
        if environment.hasClearColor_p {
            let color: Sceneapi_V1_Rgb = environment.clearColor_p
            skf_stage_set_clear_color(stage, color.r, color.g, color.b, 1)
        }
        for ibl in environment.ibl {
            if ibl.lights {
                loadIndirectLight(ibl, folder: folder)
            }
            if ibl.visible {
                loadSkybox(ibl.uid, folder: folder)
            }
        }
    }

    private func loadIndirectLight(_ ibl: Sceneapi_V1_IblDesc, folder: SceneFolder) {
        let file: String = "assets/ibl/\(ibl.uid)_ibl.ktx"
        guard let bytes = folder.data(file) else {
            print("environment file missing: \(file)")
            return
        }
        let loaded: Bool = bytes.withUnsafeBytes { raw in
            skf_stage_set_indirect_light(stage, raw.baseAddress, raw.count, ibl.intensity)
        }
        if !loaded {
            print("environment \(file) has no spherical harmonics")
        }
    }

    private func loadSkybox(_ uid: String, folder: SceneFolder) {
        let file: String = "assets/ibl/\(uid)_skybox.ktx"
        guard let bytes = folder.data(file) else {
            print("environment file missing: \(file)")
            return
        }
        _ = bytes.withUnsafeBytes { skf_stage_set_skybox(stage, $0.baseAddress, $0.count) }
    }

    deinit {}
}
