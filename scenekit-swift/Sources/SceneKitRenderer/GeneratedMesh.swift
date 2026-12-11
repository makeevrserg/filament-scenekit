import Foundation
import SceneKitCore
import SceneKitFilament

final class GeneratedMesh {
    private static let pulseRowBytes = 32

    private let engine: OpaquePointer
    private let stage: OpaquePointer
    private let materials: MaterialLibrary
    private let receivesShadows: Bool
    let id: String
    let node: Int
    let slot: Int
    private var vertices: OpaquePointer?
    private var indices: OpaquePointer?
    private var vertexCapacity = 0
    private var indexCapacity = 0
    private var entity: UInt32 = 0
    private var groupMaterials: [String?] = []
    private var inScene = false
    private var isEmpty = true
    private var flowInstance: OpaquePointer?
    private var flowMaterial: String?
    private var pulseTexture: OpaquePointer?
    private var pulseCapacity = 0
    private var appliedPulses: UInt64?
    private(set) var epoch: UInt64 = 0

    init(engine: OpaquePointer, stage: OpaquePointer, materials: MaterialLibrary, receivesShadows: Bool, id: String, node: Int, slot: Int) {
        self.engine = engine
        self.stage = stage
        self.materials = materials
        self.receivesShadows = receivesShadows
        self.id = id
        self.node = node
        self.slot = slot
    }

    func update(_ geometry: GeometryView) {
        epoch = geometry.epoch
        isEmpty = true
        guard let base = UnsafeRawPointer(bitPattern: UInt(geometry.address)) else { return hide() }
        func region(_ range: ByteRange) -> UnsafeRawBufferPointer {
            UnsafeRawBufferPointer(start: base.advanced(by: Int(range.offset)), count: Int(range.length))
        }
        let positions = region(geometry.positions)
        let normals = region(geometry.normals)
        let uvs = region(geometry.uvs)
        let triangles = region(geometry.indices)
        let count = positions.count / 12
        let indexCount = triangles.count / 4
        let trunk = geometry.groups.first?.material
        let wanted: [String?] = geometry.groups.map { $0.material ?? trunk }
        if geometry.lines || count == 0 || indexCount == 0 || normals.count != positions.count { return hide() }
        if count > vertexCapacity || indexCount > indexCapacity { allocate(count, indexCount) }
        if entity == 0 || wanted != groupMaterials { buildRenderable(wanted) }
        guard let vb = vertices, let ib = indices else { return }
        isEmpty = false
        let positionValues = Array(positions.bindMemory(to: Float.self))
        let normalValues = Array(normals.bindMemory(to: Float.self))
        let uvValues = uvs.count >= count * 8 ? Array(uvs.bindMemory(to: Float.self)) : nil
        let indexValues = Array(triangles.bindMemory(to: UInt32.self))
        let quats = orientation(count: count, positions: positionValues, normals: normalValues, uvs: uvValues, tangents: nil, indices: indexValues)
        skf_vertex_buffer_set(engine, vb, 0, positions.baseAddress, positions.count)
        quats.withUnsafeBytes { skf_vertex_buffer_set(engine, vb, 1, $0.baseAddress, $0.count) }
        if uvValues != nil {
            skf_vertex_buffer_set(engine, vb, 3, uvs.baseAddress, uvs.count)
        } else {
            [Float](repeating: 0, count: count * 2).withUnsafeBytes { skf_vertex_buffer_set(engine, vb, 3, $0.baseAddress, $0.count) }
        }
        let flow = region(geometry.flow)
        if flow.count == count * 16 {
            skf_vertex_buffer_set(engine, vb, 4, flow.baseAddress, flow.count)
        } else {
            [Float](repeating: 0, count: count * 4).withUnsafeBytes { skf_vertex_buffer_set(engine, vb, 4, $0.baseAddress, $0.count) }
        }
        indexValues.withUnsafeBufferPointer { skf_index_buffer_set(engine, ib, $0.baseAddress, $0.count) }
        for (index, group) in geometry.groups.enumerated() {
            let drawn = wanted[index] != nil ? Int(group.indexCount) : 0
            skf_renderable_set_geometry(engine, entity, index, vb, ib, Int(group.indexStart), drawn)
        }
        let bounds = positionValues.withUnsafeBufferPointer(boundingBox)
        let box = SKFBox(cx: (bounds[0] + bounds[3]) / 2, cy: (bounds[1] + bounds[4]) / 2, cz: (bounds[2] + bounds[5]) / 2,
                         hx: (bounds[3] - bounds[0]) / 2, hy: (bounds[4] - bounds[1]) / 2, hz: (bounds[5] - bounds[2]) / 2)
        skf_renderable_set_box(engine, entity, box)
    }

    func invalidate() {
        epoch = 0
        appliedPulses = nil
    }

    func pulses(_ table: Sceneapi_V1_Pulses?, revision: UInt64, data: UnsafeRawBufferPointer) {
        guard let instance = flowInstance, revision != appliedPulses else { return }
        appliedPulses = revision
        let capacity = min(max(Int(table?.capacity ?? UInt32(pulseCapacity)), 1), 256)
        if pulseTexture == nil || capacity != pulseCapacity {
            let previous = pulseTexture
            let texture = materials.createInstanceTexture(rows: capacity, columns: 2)
            skf_instance_set_texture(instance, "pulses", texture, SKFSamplerNearestClamp)
            pulseTexture = texture
            pulseCapacity = capacity
            if let previous { materials.releaseTexture(previous) }
        }
        let rowsLength = Int(table?.rows.length ?? 0)
        let count = min(Int(table?.count ?? 0), capacity, rowsLength / Self.pulseRowBytes)
        let filled = count * Self.pulseRowBytes
        var rows = UnsafeRawBufferPointer(start: nil, count: 0)
        if let table, filled > 0, let base = data.baseAddress, Int(table.rows.offset) + filled <= data.count {
            rows = UnsafeRawBufferPointer(start: base.advanced(by: Int(table.rows.offset)), count: filled)
        }
        if let pulseTexture { materials.uploadInstances(pulseTexture, rows: rows, columns: 2, height: capacity) }
        skf_instance_set_float(instance, "pulseCount", Float(count))
        skf_instance_set_float(instance, "pulseLength", table?.length ?? 0)
        skf_instance_set_float(instance, "pulseTail", table?.tail ?? 0)
        skf_instance_set_float(instance, "pulseSpread", table?.spread ?? 0)
    }

    func place(_ transform: UnsafePointer<Float>, show: Bool) {
        guard entity != 0 else { return }
        skf_transform_set(engine, entity, transform)
        let show = show && !isEmpty
        if show != inScene {
            if show { skf_stage_add(stage, entity) } else { skf_stage_remove(stage, entity) }
            inScene = show
        }
    }

    private func hide() {
        if inScene { skf_stage_remove(stage, entity) }
        inScene = false
    }

    private func allocate(_ count: Int, _ indexCount: Int) {
        destroyRenderable()
        if let vertices { skf_vertex_buffer_destroy(engine, vertices) }
        if let indices { skf_index_buffer_destroy(engine, indices) }
        vertexCapacity = max(1024, Int(Double(count) * 1.5))
        indexCapacity = max(1024, Int(Double(indexCount) * 1.5))
        let vb = skf_vertex_buffer_create(engine, UInt32(vertexCapacity), true)!
        [UInt8](repeating: 255, count: vertexCapacity * 4).withUnsafeBytes { skf_vertex_buffer_set(engine, vb, 2, $0.baseAddress, $0.count) }
        vertices = vb
        indices = skf_index_buffer_create(engine, UInt32(indexCapacity))
    }

    private func buildRenderable(_ wanted: [String?]) {
        destroyRenderable()
        guard let vb = vertices, let ib = indices else { return }
        entity = skf_entity_create(engine, true)
        let builder = skf_renderable_begin(wanted.count)
        for (index, id) in wanted.enumerated() {
            skf_renderable_geometry(builder, index, vb, ib, 0, 0)
            let instance = id.flatMap { id in index == 0 && materials.hasFlow(id) ? createFlow(id) : materials.shared(id, kind: .generated) }
            if let instance { skf_renderable_material(builder, index, instance) }
        }
        skf_renderable_build(builder, engine, entity, SKFBox(cx: 0, cy: 0, cz: 0, hx: 1, hy: 1, hz: 1), false, receivesShadows, 0)
        groupMaterials = wanted
    }

    private func createFlow(_ id: String) -> OpaquePointer? {
        if let flowInstance { return flowInstance }
        guard let instance = materials.instantiate(id, kind: .flow, instanceTransforms: nil) else { return nil }
        flowInstance = instance
        flowMaterial = id
        return instance
    }

    private func destroyRenderable() {
        guard entity != 0 else { return }
        if inScene { skf_stage_remove(stage, entity) }
        inScene = false
        skf_entity_destroy(engine, entity)
        entity = 0
    }

    func close() {
        destroyRenderable()
        if let flowInstance { materials.release(flowMaterial ?? "", instance: flowInstance) }
        flowInstance = nil
        if let pulseTexture { materials.releaseTexture(pulseTexture) }
        pulseTexture = nil
        if let vertices { skf_vertex_buffer_destroy(engine, vertices) }
        if let indices { skf_index_buffer_destroy(engine, indices) }
        vertices = nil
        indices = nil
    }
}
