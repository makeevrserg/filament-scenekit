extension PartData {
    internal convenience init(_ streams: MeshStreams) {
        self.init(
            positions: { streams.positions },
            normals: { streams.normals },
            uvs: { streams.uvs },
            indices: { streams.indices }
        )
    }
}
