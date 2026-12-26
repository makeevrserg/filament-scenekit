use crate::manifest::model::{Channel, KeyedObject, Keyframe, Tangent, Timeline};
use crate::timeline::model::TimelineBinaryError;
use crate::timeline::util::{decode_timelines, encode_timelines};
use serde_json::json;

fn build_keyframe(time: f32, value: serde_json::Value, interpolation: Option<&str>) -> Keyframe {
    Keyframe {
        time,
        value,
        interpolation: interpolation.map(str::to_owned),
        tangent_mode: None,
        tangent_in: None,
        tangent_out: None,
        broken: false,
    }
}

fn build_translation_channel() -> Channel {
    let mut spline_vec3 = build_keyframe(
        0.0,
        json!({ "kind": "vec3", "value": [1.0, -2.5, 3.25] }),
        Some("spline"),
    );
    spline_vec3.tangent_mode = Some("custom".to_string());
    spline_vec3.tangent_in = Some(Tangent {
        dt: -0.25,
        dv: json!([0.1, 0.2, -0.3]),
    });
    spline_vec3.tangent_out = Some(Tangent {
        dt: 0.75,
        dv: json!([0.0, -0.5, 0.25]),
    });
    spline_vec3.broken = true;
    Channel {
        property: "translation".to_string(),
        value_kind: "vec3".to_string(),
        keyframes: vec![
            spline_vec3,
            build_keyframe(
                4.0,
                json!({ "kind": "vec3", "value": [4.0, 5.0, 6.0] }),
                Some("linear"),
            ),
        ],
    }
}

fn build_hero_channels() -> Vec<Channel> {
    let mut opacity_start = build_keyframe(
        0.0,
        json!({ "kind": "number", "value": 0.5 }),
        Some("linear"),
    );
    opacity_start.tangent_out = Some(Tangent {
        dt: 0.5,
        dv: json!(0.25),
    });
    vec![
        build_translation_channel(),
        Channel {
            property: "opacity".to_string(),
            value_kind: "number".to_string(),
            keyframes: vec![
                opacity_start,
                build_keyframe(1.5, json!({ "value": 1.0 }), None),
            ],
        },
        Channel {
            property: "color".to_string(),
            value_kind: "color".to_string(),
            keyframes: vec![build_keyframe(
                0.0,
                json!({ "kind": "color", "value": { "r": 0.9, "g": 0.2, "b": 0.05 } }),
                Some("spline"),
            )],
        },
        Channel {
            property: "visible".to_string(),
            value_kind: "bool".to_string(),
            keyframes: vec![
                build_keyframe(0.0, json!({ "kind": "bool", "value": true }), Some("step")),
                build_keyframe(2.0, json!({ "value": false }), Some("step")),
            ],
        },
    ]
}

fn build_hud_channel() -> Channel {
    let mut fallback = build_keyframe(
        3.0,
        json!({ "kind": "custom", "nested": { "flag": true, "count": 42 } }),
        Some("step"),
    );
    fallback.tangent_in = Some(Tangent {
        dt: 0.1,
        dv: json!({ "extra": 7 }),
    });
    Channel {
        property: "label".to_string(),
        value_kind: "text".to_string(),
        keyframes: vec![
            build_keyframe(
                0.0,
                json!({ "kind": "text", "value": "start" }),
                Some("step"),
            ),
            build_keyframe(
                1.0,
                json!({ "value": "wrapped-text" }),
                Some("custom_curve"),
            ),
            build_keyframe(2.0, json!({ "value": [1.5, 2.5] }), Some("linear")),
            fallback,
        ],
    }
}

fn build_rich_timelines() -> Vec<Timeline> {
    vec![
        Timeline {
            id: "main_loop".to_string(),
            duration: 12.5,
            loop_mode: "loop".to_string(),
            keyed_objects: vec![
                KeyedObject {
                    target: "/nodes/hero".to_string(),
                    channels: build_hero_channels(),
                },
                KeyedObject {
                    target: "/materials/hud".to_string(),
                    channels: vec![build_hud_channel()],
                },
            ],
        },
        Timeline {
            id: "empty_oneshot".to_string(),
            duration: 0.0,
            loop_mode: "oneShot".to_string(),
            keyed_objects: Vec::new(),
        },
    ]
}

#[test]
fn given_rich_timelines_when_encoded_and_decoded_then_round_trips_losslessly() {
    let original = build_rich_timelines();

    let encoded = encode_timelines(&original);
    assert!(encoded.is_ok());
    let Ok(bytes) = encoded else {
        return;
    };
    let decoded = decode_timelines(&bytes);
    assert_eq!(decoded, Ok(original));
}

#[test]
fn given_empty_timelines_when_encoded_and_decoded_then_returns_empty_vec() {
    let encoded = encode_timelines(&[]);
    assert!(encoded.is_ok());
    let Ok(bytes) = encoded else {
        return;
    };
    assert_eq!(decode_timelines(&bytes), Ok(Vec::new()));
}

#[test]
fn given_corrupt_header_or_truncation_when_decoded_then_returns_expected_error() {
    let encoded = encode_timelines(&build_rich_timelines());
    assert!(encoded.is_ok());
    let Ok(valid) = encoded else {
        return;
    };

    let mut bad_magic = valid.clone();
    bad_magic[0] = b'X';
    assert_eq!(
        decode_timelines(&bad_magic),
        Err(TimelineBinaryError::InvalidMagic)
    );

    let mut bad_version = valid.clone();
    bad_version[4..8].copy_from_slice(&2u32.to_le_bytes());
    assert_eq!(
        decode_timelines(&bad_version),
        Err(TimelineBinaryError::UnsupportedVersion { version: 2 })
    );

    let mut trailing = valid.clone();
    trailing.push(0xAA);
    assert_eq!(
        decode_timelines(&trailing),
        Err(TimelineBinaryError::TrailingBytes { remaining: 1 })
    );

    let truncated = &valid[..valid.len() - 3];
    assert!(matches!(
        decode_timelines(truncated),
        Err(TimelineBinaryError::Truncated { .. })
    ));

    assert!(matches!(
        decode_timelines(&valid[..2]),
        Err(TimelineBinaryError::Truncated { offset: 0 })
    ));
}

#[test]
fn given_invalid_value_tag_or_bool_or_flags_when_decoded_then_rejects_payload() {
    let timeline = vec![Timeline {
        id: "t".to_string(),
        duration: 1.0,
        loop_mode: "loop".to_string(),
        keyed_objects: vec![KeyedObject {
            target: "n".to_string(),
            channels: vec![Channel {
                property: "p".to_string(),
                value_kind: "bool".to_string(),
                keyframes: vec![Keyframe {
                    time: 0.0,
                    value: json!({ "kind": "bool", "value": true }),
                    interpolation: Some("step".to_string()),
                    tangent_mode: None,
                    tangent_in: None,
                    tangent_out: None,
                    broken: false,
                }],
            }],
        }],
    }];
    let encoded = encode_timelines(&timeline);
    assert!(encoded.is_ok());
    let Ok(valid) = encoded else {
        return;
    };

    let value_bool_offset = valid.len() - 1;
    let value_tag_offset = valid.len() - 2;
    let flags_offset = valid.len() - 3;

    let mut bad_bool = valid.clone();
    bad_bool[value_bool_offset] = 2;
    assert_eq!(
        decode_timelines(&bad_bool),
        Err(TimelineBinaryError::InvalidBool { value: 2 })
    );

    let mut bad_tag = valid.clone();
    bad_tag[value_tag_offset] = 99;
    assert_eq!(
        decode_timelines(&bad_tag),
        Err(TimelineBinaryError::InvalidValueTag { tag: 99 })
    );

    let mut bad_flags = valid;
    bad_flags[flags_offset] |= 1 << 7;
    assert_eq!(
        decode_timelines(&bad_flags),
        Err(TimelineBinaryError::InvalidFlags {
            flags: bad_flags[flags_offset],
        })
    );
}
