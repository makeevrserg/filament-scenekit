use crate::graph::model::{Ty, UniformSpec};

const TRANSFORM: &[UniformSpec] = &[
    UniformSpec {
        name: "scale",
        ty: Ty::F3,
        assumed: &[1.0, 1.0, 1.0],
    },
    UniformSpec {
        name: "rotation",
        ty: Ty::F3,
        assumed: &[0.0, 0.0, 0.0],
    },
    UniformSpec {
        name: "translation",
        ty: Ty::F3,
        assumed: &[0.0, 0.0, 0.0],
    },
];

const IMAGE: &[UniformSpec] = &[
    UniformSpec {
        name: "layer",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "power",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "invert",
        ty: Ty::F,
        assumed: &[0.0],
    },
];

const GENERATOR: &[UniformSpec] = &[
    UniformSpec {
        name: "repetition",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "polygonSides",
        ty: Ty::F,
        assumed: &[6.0],
    },
    UniformSpec {
        name: "gamma",
        ty: Ty::F,
        assumed: &[2.2],
    },
    UniformSpec {
        name: "invert",
        ty: Ty::F,
        assumed: &[0.0],
    },
];

const MIX: &[UniformSpec] = &[
    UniformSpec {
        name: "bg",
        ty: Ty::F3,
        assumed: &[0.0, 0.0, 0.0],
    },
    UniformSpec {
        name: "fg",
        ty: Ty::F3,
        assumed: &[1.0, 1.0, 1.0],
    },
    UniformSpec {
        name: "mix",
        ty: Ty::F,
        assumed: &[0.5],
    },
];

const COLOR_CORRECTION: &[UniformSpec] = &[
    UniformSpec {
        name: "brightness",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "invert",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "hue",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "saturation",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "gamma",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "contrast",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "gain",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "exposure",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "mask",
        ty: Ty::F,
        assumed: &[1.0],
    },
];

const NOISE: &[UniformSpec] = &[
    UniformSpec {
        name: "power",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "octaves",
        ty: Ty::F,
        assumed: &[5.0],
    },
    UniformSpec {
        name: "omega",
        ty: Ty::F,
        assumed: &[0.5],
    },
    UniformSpec {
        name: "lacunarity",
        ty: Ty::F,
        assumed: &[2.0],
    },
    UniformSpec {
        name: "invert",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "gamma",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "contrast",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "seed",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "phase",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "loopCells",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "vertexOctaves",
        ty: Ty::F,
        assumed: &[0.0],
    },
];

const RANGE: &[UniformSpec] = &[
    UniformSpec {
        name: "input",
        ty: Ty::F3,
        assumed: &[0.5, 0.5, 0.5],
    },
    UniformSpec {
        name: "inputMin",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "inputMax",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "outputMin",
        ty: Ty::F,
        assumed: &[0.0],
    },
    UniformSpec {
        name: "outputMax",
        ty: Ty::F,
        assumed: &[1.0],
    },
    UniformSpec {
        name: "levels",
        ty: Ty::F,
        assumed: &[8.0],
    },
    UniformSpec {
        name: "clamp",
        ty: Ty::F,
        assumed: &[1.0],
    },
];

const COLOR: &[UniformSpec] = &[UniformSpec {
    name: "color",
    ty: Ty::F3,
    assumed: &[1.0, 1.0, 1.0],
}];

const NONE: &[UniformSpec] = &[];

pub(crate) fn select_node_table(node_type: &str) -> &'static [UniformSpec] {
    match node_type {
        "scenekit_transform" => TRANSFORM,
        "scenekit_image" => IMAGE,
        "scenekit_gradient_generator" => GENERATOR,
        "mix" => MIX,
        "scenekit_color_correction" => COLOR_CORRECTION,
        "scenekit_noise" => NOISE,
        "scenekit_range" => RANGE,
        "scenekit_color" => COLOR,
        _ => NONE,
    }
}
