import Foundation
import SceneKitFilament

extension SceneRenderer {
    internal func applyProperties() {
        for property in frame.properties {
            guard Int(property.index) < routes.count else { continue }
            switch routes[Int(property.index)] {
            case .ignored:
                break

            case .saturation:
                if let value = firstComponent(property) { look.setSaturation(value) }

            case .cameraFov:
                if let value = firstComponent(property), let lens = activeCamera {
                    stage.setLens(yfov: value, near: lens.near, far: lens.far)
                }

            case let .light(target, field):
                if let value = firstComponent(property) { target.update(field, value) }

            case let .materialOverride(uniform):
                applyMaterialOverride(uniform, property)
            }
        }
        lightUpdates.forEach(applyLightUpdate)
    }

    internal func buildRoute(_ pointer: String) -> PropertyRoute {
        let parts: [String] = pointer.split(separator: "/").map(String.init)
        guard let kind = parts.first else {
            return .ignored
        }
        if kind == "render_settings" {
            return parts.dropFirst().joined(separator: "/") == "tone_mapping/saturation" ? .saturation : .ignored
        }
        guard parts.count > 1 else {
            return .ignored
        }
        let id: String = parts[1]
        let path: String = parts.dropFirst(Self.propertyPathPrefixCount).joined(separator: "/")
        switch kind {
        case "materialOverrides":
            return materials.findUniform(id, path: path).map { .materialOverride($0) } ?? .ignored

        case "lights":
            return buildLightRoute(id, path)

        case "cameras":
            return path == "yfov" && id == activeCamera?.id ? .cameraFov : .ignored

        default:
            return .ignored
        }
    }

    private func buildLightRoute(_ id: String, _ path: String) -> PropertyRoute {
        let field: LightField
        switch path {
        case "intensity":
            field = .intensity

        case "innerConeAngle":
            field = .innerCone

        case "outerConeAngle":
            field = .outerCone

        default:
            return .ignored
        }
        let target: LightTarget = lightTargets[id] ?? LightTarget(nodes: lightNodes.filter { $0.light.id == id })
        lightTargets[id] = target
        return .light(target, field)
    }

    private func firstComponent(_ property: Sceneapi_V1_Property) -> Float? {
        switch property.value {
        case let .number(number)?:
            Float(number)

        case let .flag(flag)?:
            flag ? 1 : 0

        case let .vector(vector)?:
            vector.components.first.map(Float.init)

        default:
            nil
        }
    }

    private func applyMaterialOverride(_ uniform: MaterialUniform, _ property: Sceneapi_V1_Property) {
        switch property.value {
        case let .number(number)?:
            materials.setUniform(uniform, [Float(number)])

        case let .flag(flag)?:
            materials.setUniform(uniform, [flag ? 1 : 0])

        case let .vector(vector)? where !vector.components.isEmpty:
            materials.setUniform(uniform, vector.components.map(Float.init))

        default:
            break
        }
    }

    private func applyLightUpdate(_ target: LightTarget) {
        guard target.intensity != nil || target.inner != nil || target.outer != nil else {
            return
        }
        for node in target.nodes {
            if let value = target.intensity, value != node.intensity {
                node.intensity = value
                setIntensity(node.entity, lightType(node.light), value)
            }
            let inner: Float = target.inner ?? node.innerCone
            let outer: Float = target.outer ?? node.outerCone
            if target.inner != nil || target.outer != nil, inner != node.innerCone || outer != node.outerCone {
                node.innerCone = inner
                node.outerCone = outer
                skf_light_set_spot_cone(engine, node.entity, inner, outer)
            }
        }
        target.intensity = nil
        target.inner = nil
        target.outer = nil
    }

    internal func setIntensity(_ entity: UInt32, _ type: SKFLightType, _ value: Float) {
        switch type {
        case SKFLightDirectional:
            skf_light_set_intensity(engine, entity, value)

        case SKFLightSpot:
            skf_light_set_intensity_candela(engine, entity, value / (Self.sphereFactor * .pi))

        default:
            skf_light_set_intensity_candela(engine, entity, value)
        }
    }
}
