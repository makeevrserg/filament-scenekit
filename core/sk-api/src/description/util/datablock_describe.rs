use crate::v1::{
    DatablockDesc, IndexType, PlaneDesc, PrimitiveDesc, PrimitivesDesc, ProceduralDesc, Slice,
    SphereDesc, datablock_desc, procedural_desc,
};
use sk_core::manifest::model::{Accessor, Datablock, Primitive, Procedural};

fn select_index_type(indices: Option<&Accessor>) -> IndexType {
    match indices {
        Some(accessor) if accessor.component_type == "u16" => IndexType::U16,
        _ => IndexType::U32,
    }
}

fn describe_slice(accessor: &Accessor) -> Option<Slice> {
    let data = accessor.data.as_ref().filter(|data| !data.uri.is_empty())?;
    Some(Slice {
        uri: data.uri.clone(),
        offset: data.byte_offset,
        length: data.byte_length?,
    })
}

fn find_attribute(primitive: &Primitive, kind: &str) -> Option<Slice> {
    let attribute = primitive
        .attributes
        .iter()
        .find(|attribute| attribute.semantic.kind == kind && attribute.semantic.set == 0)?;
    describe_slice(&attribute.accessor)
}

fn describe_primitive(primitive: &Primitive) -> PrimitiveDesc {
    PrimitiveDesc {
        material: primitive.material.clone(),
        positions: find_attribute(primitive, "position"),
        normals: find_attribute(primitive, "normal"),
        uvs: find_attribute(primitive, "texCoord"),
        colors: find_attribute(primitive, "color"),
        tangents: find_attribute(primitive, "tangent"),
        indices: primitive.indices.as_ref().and_then(describe_slice),
        index_type: i32::from(select_index_type(primitive.indices.as_ref())),
        baked: primitive.baked.as_ref().map(|data| Slice {
            uri: data.uri.clone(),
            offset: data.byte_offset,
            length: data.byte_length.unwrap_or_default(),
        }),
    }
}

fn describe_procedural(procedural: &Procedural, block: &Datablock) -> ProceduralDesc {
    let shape = match procedural {
        Procedural::Sphere(sphere) => Some(procedural_desc::Shape::Sphere(SphereDesc {
            radius: sphere.radius,
            segments: sphere.segments,
        })),
        Procedural::Plane(plane) => Some(procedural_desc::Shape::Plane(PlaneDesc {
            width: plane.size[0],
            depth: plane.size[1],
            segments_x: plane.segments[0],
            segments_y: plane.segments[1],
            orientation: plane.orientation.clone(),
        })),
        Procedural::Unsupported => None,
    };
    ProceduralDesc {
        shape,
        material: block
            .primitives
            .first()
            .and_then(|primitive| primitive.material.clone()),
    }
}

pub(crate) fn describe_datablock(block: &Datablock) -> DatablockDesc {
    let source = match &block.procedural {
        Some(procedural) => {
            datablock_desc::Source::Procedural(describe_procedural(procedural, block))
        }
        None => datablock_desc::Source::Primitives(PrimitivesDesc {
            primitives: block.primitives.iter().map(describe_primitive).collect(),
        }),
    };
    DatablockDesc {
        uid: block.uid.clone(),
        name: block.name.clone(),
        source: Some(source),
    }
}
