import SceneKitCore
import SceneKitFilament

internal final class GeneratedMesh {
    private static let pulseRowBytes: Int = 32
    private static let pulseColumns: Int = 2
    private static let maxPulses: Int = 256
    private static let minimumCapacity: Int = 1_024
    private static let capacityGrowth: Double = 1.5
    private static let opaqueWhite: UInt8 = 255

    internal let id: String
    internal let node: Int
    internal let slot: Int
    internal private(set) var epoch: UInt64 = 0

    private let engine: OpaquePointer
    private let stage: OpaquePointer
    private let materials: MaterialLibrary
    private let receivesShadows: Bool
    private var vertices: OpaquePointer?
    private var indices: OpaquePointer?
    private var vertexCapacity: Int = 0
    private var indexCapacity: Int = 0
    private var entity: UInt32 = 0
    private var groupMaterials: [String?] = []
    private var inScene: Bool = false
    private var isEmpty: Bool = true
    private var flowInstance: OpaquePointer?
    private var flowMaterial: String?
    private var pulseTexture: OpaquePointer?
    private var pulseCapacity: Int = 0
    private var appliedPulses: UInt64?

    internal init(
        engine: OpaquePointer,
        stage: OpaquePointer,
        materials: MaterialLibrary,
        receivesShadows: Bool,
        id: String,
        node: Int,
        slot: Int
    ) {
        self.engine = engine
        self.stage = stage
        self.materials = materials
        self.receivesShadows = receivesShadows
        self.id = id
        self.node = node
        self.slot = slot
    }

    internal func update(_ geometry: GeometryView) {
        epoch = geometry.epoch
        isEmpty = true
        guard let base = UnsafeRawPointer(bitPattern: UInt(geometry.address)) else {
            hide()
            return
        }
        func region(_ range: ByteRange) -> UnsafeRawBufferPointer {
            UnsafeRawBufferPointer(start: base.advanced(by: Int(range.offset)), count: Int(range.length))
        }
        let positions: UnsafeRawBufferPointer = region(geometry.positions)
        let normals: UnsafeRawBufferPointer = region(geometry.normals)
        let triangles: UnsafeRawBufferPointer = region(geometry.indices)
        let count: Int = positions.count / VertexLayout.positionBytes
        let indexCount: Int = triangles.count / MemoryLayout<UInt32>.size
        let trunk: String? = geometry.groups.first?.material
        let wanted: [String?] = geometry.groups.map { $0.material ?? trunk }
        if geometry.lines || count == 0 || indexCount == 0 || normals.count != positions.count {
            hide()
            return
        }
        if count > vertexCapacity || indexCount > indexCapacity {
            allocate(count, indexCount)
        }
        if entity == 0 || wanted != groupMaterials {
            buildRenderable(wanted)
        }
        guard let vertexBuffer = vertices, let indexBuffer = indices else {
            return
        }
        isEmpty = false
        let streams: MeshStreams = .init(
            positions: Array(positions.bindMemory(to: Float.self)),
            normals: Array(normals.bindMemory(to: Float.self)),
            uvs: Array(region(geometry.uvs).bindMemory(to: Float.self)),
            indices: Array(triangles.bindMemory(to: UInt32.self))
        )
        streams.uploadVertices(
            engine: engine,
            buffer: vertexBuffer,
            positions: positions,
            uvBytes: region(geometry.uvs),
            flow: region(geometry.flow)
        )
        streams.indices.withUnsafeBufferPointer { skf_index_buffer_set(engine, indexBuffer, $0.baseAddress, $0.count) }
        for (index, group) in geometry.groups.enumerated() {
            let drawn: Int = wanted[index] != nil ? Int(group.indexCount) : 0
            skf_renderable_set_geometry(engine, entity, index, vertexBuffer, indexBuffer, Int(group.indexStart), drawn)
        }
        updateBounds(streams.positions)
    }

    internal func invalidate() {
        epoch = 0
        appliedPulses = nil
    }

    private func updateBounds(_ positions: [Float]) {
        let bounds: [Float] = positions.withUnsafeBufferPointer(MeshMath.boundingBox)
        let box: SKFBox = MeshMath.box(
            lower: SIMD3(bounds.prefix(VertexLayout.positionComponents)),
            upper: SIMD3(bounds.suffix(VertexLayout.positionComponents)),
            minimumHalfExtent: 0
        )
        skf_renderable_set_box(engine, entity, box)
    }

    internal func pulses(_ table: Sceneapi_V1_Pulses?, revision: UInt64, data: UnsafeRawBufferPointer) {
        guard let instance = flowInstance, revision != appliedPulses else {
            return
        }
        appliedPulses = revision
        let capacity: Int = min(max(Int(table?.capacity ?? UInt32(pulseCapacity)), 1), Self.maxPulses)
        if pulseTexture == nil || capacity != pulseCapacity {
            let previous: OpaquePointer? = pulseTexture
            let texture: OpaquePointer = materials.createInstanceTexture(rows: capacity, columns: Self.pulseColumns)
            skf_instance_set_texture(instance, "pulses", texture, SKFSamplerNearestClamp)
            pulseTexture = texture
            pulseCapacity = capacity
            if let previous {
                materials.releaseTexture(previous)
            }
        }
        let rowsLength: Int = .init(table?.rows.length ?? 0)
        let count: Int = min(Int(table?.count ?? 0), capacity, rowsLength / Self.pulseRowBytes)
        let filled: Int = count * Self.pulseRowBytes
        var rows: UnsafeRawBufferPointer = .init(start: nil, count: 0)
        if let table, filled > 0, let base = data.baseAddress, Int(table.rows.offset) + filled <= data.count {
            rows = UnsafeRawBufferPointer(start: base.advanced(by: Int(table.rows.offset)), count: filled)
        }
        if let pulseTexture {
            materials.uploadInstances(pulseTexture, rows: rows, columns: Self.pulseColumns, height: capacity)
        }
        skf_instance_set_float(instance, "pulseCount", Float(count))
        skf_instance_set_float(instance, "pulseLength", table?.length ?? 0)
        skf_instance_set_float(instance, "pulseTail", table?.tail ?? 0)
        skf_instance_set_float(instance, "pulseSpread", table?.spread ?? 0)
    }

    internal func place(_ transform: UnsafePointer<Float>, show: Bool) {
        guard entity != 0 else {
            return
        }
        skf_transform_set(engine, entity, transform)
        let visible: Bool = show && !isEmpty
        if visible != inScene {
            if visible {
                skf_stage_add(stage, entity)
            } else {
                skf_stage_remove(stage, entity)
            }
            inScene = visible
        }
    }

    internal func close() {
        destroyRenderable()
        if let flowInstance {
            materials.release(flowMaterial ?? "", instance: flowInstance)
        }
        flowInstance = nil
        if let pulseTexture {
            materials.releaseTexture(pulseTexture)
        }
        pulseTexture = nil
        destroyBuffers()
    }

    internal func hide() {
        if inScene {
            skf_stage_remove(stage, entity)
        }
        inScene = false
    }

    private func allocate(_ count: Int, _ indexCount: Int) {
        destroyRenderable()
        destroyBuffers()
        vertexCapacity = max(Self.minimumCapacity, Int(Double(count) * Self.capacityGrowth))
        indexCapacity = max(Self.minimumCapacity, Int(Double(indexCount) * Self.capacityGrowth))
        guard
            let vertexBuffer = skf_vertex_buffer_create(engine, UInt32(vertexCapacity), true),
            let indexBuffer = skf_index_buffer_create(engine, UInt32(indexCapacity))
        else {
            preconditionFailure("Filament could not allocate buffers for \(vertexCapacity) vertices")
        }
        let colors: [UInt8] = .init(repeating: Self.opaqueWhite, count: vertexCapacity * VertexLayout.colorComponents)
        colors.withUnsafeBytes { raw in
            skf_vertex_buffer_set(engine, vertexBuffer, VertexLayout.colorSlot, raw.baseAddress, raw.count)
        }
        vertices = vertexBuffer
        indices = indexBuffer
    }

    private func buildRenderable(_ wanted: [String?]) {
        destroyRenderable()
        guard let vertexBuffer = vertices, let indexBuffer = indices else {
            return
        }
        entity = skf_entity_create(engine, true)
        let builder: OpaquePointer? = skf_renderable_begin(wanted.count)
        for (index, materialId) in wanted.enumerated() {
            skf_renderable_geometry(builder, index, vertexBuffer, indexBuffer, 0, 0)
            let instance: OpaquePointer? = materialId.flatMap { material in
                index == 0 && materials.hasFlow(material)
                    ? createFlow(material)
                    : materials.shared(material, kind: .generated)
            }
            if let instance {
                skf_renderable_material(builder, index, instance)
            }
        }
        let unitBox: SKFBox = .init(cx: 0, cy: 0, cz: 0, hx: 1, hy: 1, hz: 1)
        skf_renderable_build(builder, engine, entity, unitBox, false, receivesShadows, 0)
        groupMaterials = wanted
    }

    private func createFlow(_ id: String) -> OpaquePointer? {
        if let flowInstance {
            return flowInstance
        }
        guard let instance = materials.instantiate(id, kind: .flow, instanceTransforms: nil) else {
            return nil
        }
        flowInstance = instance
        flowMaterial = id
        return instance
    }

    private func destroyRenderable() {
        guard entity != 0 else {
            return
        }
        if inScene {
            skf_stage_remove(stage, entity)
        }
        inScene = false
        skf_entity_destroy(engine, entity)
        entity = 0
    }

    private func destroyBuffers() {
        if let vertices {
            skf_vertex_buffer_destroy(engine, vertices)
        }
        if let indices {
            skf_index_buffer_destroy(engine, indices)
        }
        vertices = nil
        indices = nil
    }

    deinit {}
}
